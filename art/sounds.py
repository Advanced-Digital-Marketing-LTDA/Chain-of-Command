"""Makes every sound of the game out of noise and sines, and writes them to game/sounds/*.ogg.

Each sound comes out the same every time. The loops end where they begin.
"""

from pathlib import Path

import numpy as np
import soundfile
from scipy.signal import butter, sosfilt, sosfiltfilt

SOUNDS = Path(__file__).parent.parent / "game" / "sounds"
RATE = 44100
random = np.random.default_rng(1939)


def seconds(length):
    return np.arange(int(length * RATE)) / RATE


def noise(length):
    return random.standard_normal(int(length * RATE))


def low(sound, hertz, order=2):
    return sosfilt(butter(order, hertz, "low", fs=RATE, output="sos"), sound)


def high(sound, hertz, order=2):
    return sosfilt(butter(order, hertz, "high", fs=RATE, output="sos"), sound)


def band(sound, bottom, top, order=2):
    return sosfilt(butter(order, (bottom, top), "band", fs=RATE, output="sos"), sound)


def fades(length, in_, lasts):
    """Comes up in the first `in_` seconds, and is down to a third after `lasts` more."""
    time = seconds(length)
    return np.minimum(time / in_, 1) * np.exp(-np.maximum(time - in_, 0) / lasts)


def add(sound, other, at=0.0, loud=1.0):
    start = min(int(at * RATE), len(sound))
    end = min(start + len(other), len(sound))
    sound[start:end] += loud * other[: end - start]
    return sound


def thump(length, start, end, lasts):
    """A tone that falls from one pitch to another, as a blast does."""
    time = seconds(length)
    pitch = end + (start - end) * np.exp(-time / (lasts * 0.4))
    return np.sin(2 * np.pi * np.cumsum(pitch) / RATE) * fades(length, 0.002, lasts)


def echoes(length, lasts, hertz, trees=26):
    """What comes back from the edge of the woods: a hiss that dies down, and single trees."""
    tail = low(noise(length), hertz) * fades(length, 0.05, lasts)
    for _ in range(trees):
        at = random.uniform(0.04, length * 0.6)
        add(tail, low(noise(0.05), hertz * 1.4) * fades(0.05, 0.004, 0.015), at, 1.6 * np.exp(-at / lasts))
    return tail / np.abs(tail).max()


def shot(crack, body, weight, length=1.5, tail=0.3):
    """The crack of the bullet, the blast at the muzzle and its echo."""
    sound = np.zeros(int(length * RATE))
    add(sound, high(noise(0.012), 2500) * fades(0.012, 0.0003, 0.0025), 0, crack)
    add(sound, band(noise(0.25), 180, body) * fades(0.25, 0.001, 0.028), 0.001, 1.4)
    add(sound, thump(0.25, 190, 55, 0.05), 0.001, weight)
    add(sound, echoes(length - 0.03, 0.28, 1500), 0.03, tail)
    return np.tanh(1.6 * sound)


def far(sound, hertz, tail):
    """The same from far away: the air has swallowed the high notes, and the echo is as loud as the shot."""
    length = len(sound) / RATE + 0.6
    longer = np.zeros(int(length * RATE))
    add(longer, low(sound, hertz, 1))
    add(longer, echoes(length - 0.08, 0.45, hertz * 0.8), 0.08, tail)
    return longer


def explosion(length, weight, debris):
    sound = np.zeros(int(length * RATE))
    add(sound, noise(0.03) * fades(0.03, 0.0005, 0.006), 0, 1.2)
    add(sound, low(noise(1.2), 700) * fades(1.2, 0.003, 0.16), 0, 4.0)
    add(sound, low(noise(length), 160) * fades(length, 0.01, 0.5), 0, 5.0 * weight)
    add(sound, thump(1.2, 85, 26, 0.32), 0, 1.9 * weight)
    add(sound, echoes(length - 0.1, 0.7, 700), 0.1, 0.5)
    # Earth and frozen snow come down again.
    for _ in range(debris):
        at = random.gamma(4, 0.24) + 0.3
        add(sound, band(noise(0.04), 500, random.uniform(1500, 5000)) * fades(0.04, 0.001, 0.008), at, random.uniform(0.03, 0.22))
    return np.tanh(1.3 * sound)


def click(pitch, length=0.09, dull=0.015):
    """Steel on steel."""
    time = seconds(length)
    sound = sum(np.sin(2 * np.pi * pitch * part * time + part) * np.exp(-time / (dull / part**0.5)) for part in (1, 1.51, 2.37, 3.3))
    return sound * 0.25 + high(noise(length), 3000) * fades(length, 0.0005, 0.004) * 0.6


def slide(length):
    """A bolt that moves along its way."""
    time = seconds(length)
    return band(noise(length), 1400, 5200) * np.sin(np.pi * time / length) ** 1.5 * 0.16


def bolt():
    """As long as `Rifle` takes to show it: two seconds."""
    sound = np.zeros(2 * RATE)
    add(sound, click(1900), 0.62, 0.7)
    add(sound, slide(0.2), 0.7)
    add(sound, click(1500), 0.91, 0.9)
    add(sound, click(5200, 0.25, 0.05), 1.0, 0.18)
    add(sound, slide(0.24), 1.05)
    add(sound, click(1250), 1.29, 1.0)
    add(sound, click(2100), 1.86, 0.7)
    return sound


def clip():
    """Five seconds: the bolt opens, five rounds are pressed in, and it shuts."""
    sound = np.zeros(5 * RATE)
    add(sound, click(1900), 0.45, 0.7)
    add(sound, slide(0.25), 0.6)
    add(sound, click(1500), 0.9, 0.9)
    add(sound, click(2600), 1.45, 0.4)
    for index in range(5):
        add(sound, click(1700 + 90 * index, dull=0.008), 1.9 + index * 0.32, 0.5)
        add(sound, slide(0.12), 1.8 + index * 0.32, 0.8)
    add(sound, click(3900, 0.2, 0.04), 3.75, 0.35)
    add(sound, slide(0.3), 4.05)
    add(sound, click(1250), 4.4, 1.0)
    add(sound, click(2100), 4.85, 0.7)
    return sound


def one_round():
    sound = np.zeros(int(1.5 * RATE))
    add(sound, slide(0.15), 0.6)
    add(sound, click(1650), 0.8, 0.7)
    return sound


def magazine():
    """Four seconds: the empty magazine comes off, and a full one goes on."""
    sound = np.zeros(4 * RATE)
    add(sound, click(1400), 0.6, 0.8)
    add(sound, slide(0.2), 0.65, 0.7)
    add(sound, click(1100, dull=0.02), 2.2, 0.8)
    add(sound, click(1700), 2.45, 1.0)
    add(sound, slide(0.2), 3.2)
    add(sound, click(1300), 3.45, 1.0)
    return sound


def burst(round_):
    """Six rounds, as far apart as `Gunfire` draws them."""
    sound = np.zeros(int(2.2 * RATE))
    for index in range(6):
        add(sound, round_, index * 0.09, random.uniform(0.85, 1.0))
    return np.tanh(sound)


def step():
    """A boot that packs dry snow: hundreds of grains that break."""
    length = 0.34
    sound = np.zeros(int(length * RATE))
    for _ in range(260):
        at = random.beta(2.0, 3.2) * 0.26
        add(sound, band(noise(0.006), 900, random.uniform(2200, 6500)) * fades(0.006, 0.0004, 0.0016), at, random.uniform(0.1, 1.0))
    add(sound, low(noise(0.16), 220) * fades(0.16, 0.02, 0.03), 0.02, 1.6)
    return sound


def whiz():
    """A bullet that passes close by."""
    length = 0.42
    time = seconds(length)
    pitch = np.where(time < 0.09, 3400, 3400 - 9000 * (time - 0.09)).clip(1100)
    hiss = band(noise(length), 1800, 6500) * np.exp(-((time - 0.09) ** 2) / 0.0035)
    whine = np.sin(2 * np.pi * np.cumsum(pitch * random.uniform(0.85, 1.1)) / RATE) * np.exp(-np.abs(time - 0.1) / 0.06)
    sound = 0.8 * hiss + 0.25 * whine
    return add(sound, high(noise(0.01), 2000) * fades(0.01, 0.0003, 0.002), 0.075, 1.6)


def ringing():
    """Ears after a shell: a few high notes that beat against each other."""
    at = seconds(7.0)
    notes = [(4100, 1.0), (4107, 0.7), (5230, 0.5), (6480, 0.25)]
    return sum(loud * np.sin(2 * np.pi * hertz * at) for hertz, loud in notes) * fades(7.0, 0.05, 2.2)


def telephone():
    """The bell of a field telephone, cranked twice."""
    sound = np.zeros(int(2.4 * RATE))
    for start in (0.0, 1.0):
        for stroke in range(18):
            time = seconds(0.35)
            pitch = 1480 if stroke % 2 else 1760
            bell = sum(np.sin(2 * np.pi * pitch * part * time) * np.exp(-time * 7 * part) / part for part in (1, 2.76, 5.4))
            add(sound, bell, start + stroke * 0.04, 0.3)
    return sound


def loop(length, make):
    """Lays the end of a longer sound over its beginning, so that it can go on for ever."""
    overlap = min(2.0, length / 4)
    longer = make(length + overlap)
    count, laps = int(length * RATE), int(overlap * RATE)
    part = np.sin(np.linspace(0, np.pi / 2, laps))
    sound = longer[:count].copy()
    sound[:laps] = longer[:laps] * part + longer[count : count + laps] * part[::-1]
    return sound


def wanders(length, slow):
    """A level that drifts between about 0 and 1."""
    points = random.standard_normal(int(length / slow) + 4)
    smooth = np.interp(np.linspace(0, len(points) - 1, int(length * RATE)), np.arange(len(points)), points)
    return np.clip(0.5 + 0.3 * sosfiltfilt(butter(1, 1.0 / slow, "low", fs=RATE, output="sos"), smooth), 0, 1.3)


def wind(length):
    howl = band(noise(length), 260, 520) * wanders(length, 2.5) ** 2
    hiss = band(noise(length), 900, 3200, 1) * wanders(length, 1.4) ** 2
    return low(noise(length), 210) * (0.5 + wanders(length, 3)) * 1.6 + howl * 0.9 + hiss * 0.13


def front(length):
    """Guns on other parts of the front, many kilometres away."""
    sound = np.zeros(int(length * RATE))
    at = 0.3
    while at < length - 3:
        heavy = random.uniform(0.3, 1.0)
        add(sound, low(noise(2.6), random.uniform(55, 110)) * fades(2.6, 0.06, 0.5), at, heavy * 3)
        at += random.exponential(0.9) + 0.12
    return sound + low(noise(length), 60) * 0.15


def engine(length, fires, clatter):
    """An engine that fires this often in a second, with the clatter of tracks if there are any."""
    time = seconds(length)
    uneven = 1 + 0.012 * np.sin(2 * np.pi * 0.5 * time) + 0.006 * np.sin(2 * np.pi * 1.5 * time)
    phase = np.cumsum(fires * uneven) / RATE
    knocks = np.exp(-(phase % 1.0) * 5) - 0.18
    sound = low(knocks, 420) * 1.3 + np.sin(2 * np.pi * phase / 2) * 0.35 + low(noise(length), 500) * (0.25 + 0.6 * (knocks > 0.2)) * 0.7
    if clatter:
        for at in np.arange(0, length - 0.1, 0.0833):
            add(sound, band(noise(0.06), 900, 3800) * fades(0.06, 0.001, 0.012), at + random.uniform(0, 0.008), random.uniform(0.3, 0.6))
            add(sound, click(random.uniform(700, 1300), 0.06, 0.01), at, 0.16)
    return sound


def drone(length):
    """Two aircraft engines that don't run quite alike, so that they throb, from far enough away to be deep."""
    return low(engine(length, 88, False) + 0.8 * engine(length, 90, False), 700)


def write(name, sound, loud=0.95):
    SOUNDS.mkdir(exist_ok=True)
    sound = sound / np.abs(sound).max() * loud
    soundfile.write(SOUNDS / f"{name}.ogg", sound, RATE, format="OGG", subtype="VORBIS")
    print(f"{name}: {len(sound) / RATE:.1f} s")


def ends_softly(sound):
    count = min(len(sound), int(0.05 * RATE))
    sound = sound.copy()
    sound[-count:] *= np.linspace(1, 0, count)
    return sound


def main():
    for index in range(3):
        rifle, cannon, shell = shot(1.0, 2600, 1.0), shot(0.6, 1300, 2.6, 2.4, 0.5), explosion(3.6, 1.0, 130)
        round_ = shot(0.8, 3000, 0.7, 0.8, 0.2)
        six = burst(shot(0.7, 2200, 1.3, 1.4, 0.3))
        several = {
            "rifle": rifle, "rifle_far": far(rifle, 1100, 0.45),
            "round": round_, "burst": six, "burst_far": far(six, 1000, 0.4),
            "cannon": cannon, "cannon_far": far(cannon, 420, 0.6),
            "explosion": shell, "explosion_far": far(shell, 300, 0.35),
            "grenade": explosion(2.0, 0.45, 50), "whiz": whiz(),
        }
        for name, sound in several.items():
            write(f"{name}_{index}", ends_softly(sound))
    for index in range(5):
        write(f"step_{index}", ends_softly(step()))
    for name, make in {"bolt": bolt, "clip": clip, "magazine": magazine, "one_round": one_round, "telephone": telephone}.items():
        write(name, ends_softly(make()))
    write("wind", loop(24, wind))
    write("front", loop(30, front))
    write("tank", loop(6, lambda length: engine(length, 34, True)))
    write("truck", loop(6, lambda length: engine(length, 52, False)))
    write("plane", loop(6, drone))
    write("ringing", ends_softly(ringing()))


if __name__ == "__main__":
    main()
