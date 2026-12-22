#!/usr/bin/env python3
"""Generate all binary assets for Chaos District (pure stdlib, no Pillow).

- Transparent RGBA PNG touch buttons under assets/buttons/<category>/
- Launcher icons under android_res/mipmap-*/
- WAV sound effects + a music loop under assets/sfx/ and assets/music/

Run:  python3 tools/generate_assets.py
"""
import math, os, random, struct, wave, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def write_png(path, w, h, pixels):
    """pixels: list of rows, each row is bytes of RGBA * w."""
    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    raw = b"".join(b"\x00" + row for row in pixels)
    png = (b"\x89PNG\r\n\x1a\n"
           + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
           + chunk(b"IDAT", zlib.compress(raw, 9))
           + chunk(b"IEND", b""))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(png)


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.px = bytearray(w * h * 4)  # transparent

    def set(self, x, y, color):
        if 0 <= x < self.w and 0 <= y < self.h:
            i = (y * self.w + x) * 4
            self.px[i:i+4] = bytes(color)

    def rect(self, x, y, w, h, color):
        for yy in range(int(y), int(y + h)):
            for xx in range(int(x), int(x + w)):
                self.set(xx, yy, color)

    def circle(self, cx, cy, r, color):
        for yy in range(int(cy - r), int(cy + r) + 1):
            for xx in range(int(cx - r), int(cx + r) + 1):
                if (xx - cx) ** 2 + (yy - cy) ** 2 <= r * r:
                    self.set(xx, yy, color)

    def ring(self, cx, cy, r, t, color):
        for yy in range(int(cy - r - t), int(cy + r + t) + 1):
            for xx in range(int(cx - r - t), int(cx + r + t) + 1):
                d = math.sqrt((xx - cx) ** 2 + (yy - cy) ** 2)
                if abs(d - r) <= t:
                    self.set(xx, yy, color)

    def line(self, x1, y1, x2, y2, t, color):
        steps = max(1, int(math.hypot(x2 - x1, y2 - y1) * 2))
        for s in range(steps + 1):
            x = x1 + (x2 - x1) * s / steps
            y = y1 + (y2 - y1) * s / steps
            self.circle(x, y, t, color)

    def rows(self):
        return [bytes(self.px[y * self.w * 4:(y + 1) * self.w * 4])
                for y in range(self.h)]

    def save(self, path):
        write_png(path, self.w, self.h, self.rows())


SLATE = (52, 74, 96, 165)
SLATE_LIGHT = (150, 190, 220, 230)
STEEL = (190, 205, 220, 255)
DARK = (20, 30, 42, 255)
GOLD = (232, 184, 96, 255)
RED = (214, 74, 74, 255)
GREEN = (96, 200, 130, 255)
WHITE = (240, 246, 252, 255)


def base_button(tint=SLATE):
    c = Canvas(128, 128)
    c.circle(64, 64, 60, tint)
    c.ring(64, 64, 59, 3, SLATE_LIGHT)
    c.ring(64, 64, 47, 2, (120, 155, 190, 160))
    c.circle(64, 64, 47, (30, 44, 62, 70))
    return c


def chevron(c, cx, cy, up=True, color=STEEL, s=14):
    for i in range(s):
        wdt = s - i
        y = cy + (i if up else s - i)
        c.rect(cx - wdt, y, wdt * 2 + 1, 3, color)


def make_buttons():
    B = os.path.join(ROOT, "assets", "buttons")

    # ---- joystick category -------------------------------------------------
    c = base_button()
    for (dx, dy, up) in [(0, -38, True), (0, 38, False)]:
        chevron(c, 64 + dx, 64 + dy - 7, up)
    c.save(f"{B}/joystick/stick_base.png")

    c = Canvas(128, 128)
    c.circle(64, 64, 34, (88, 112, 140, 210))
    c.ring(64, 64, 33, 3, SLATE_LIGHT)
    c.ring(64, 64, 20, 2, (160, 195, 225, 200))
    chevron(c, 64, 50, True, STEEL, 8)
    chevron(c, 64, 86, False, STEEL, 8)
    c.save(f"{B}/joystick/stick_knob.png")

    c = base_button()
    c.line(64, 20, 64, 44, 3, GOLD); c.line(64, 84, 64, 108, 3, GOLD)
    c.line(20, 64, 44, 64, 3, GOLD); c.line(84, 64, 108, 64, 3, GOLD)
    c.ring(64, 64, 13, 3, GOLD)
    c.save(f"{B}/joystick/aim_base.png")

    # ---- combat category ---------------------------------------------------
    c = base_button()
    c.line(38, 92, 84, 40, 9, (176, 126, 72, 255))      # wooden bat
    c.line(76, 48, 92, 32, 11, (196, 146, 88, 255))
    c.line(40, 90, 30, 102, 5, (120, 82, 46, 255))
    c.save(f"{B}/combat/melee.png")

    c = base_button()
    for i, dx in enumerate((-22, 0, 22)):               # bullets
        c.rect(64 + dx - 6, 34, 12, 24, GOLD)
        c.rect(64 + dx - 6, 58, 12, 30, (150, 110, 50, 255))
        c.rect(64 + dx - 6, 84, 12, 8, RED)
    c.save(f"{B}/combat/reload.png")

    c = base_button()
    chevron(c, 50, 44, True, GREEN, 18)
    chevron(c, 50, 66, False, GREEN, 18)
    c.save(f"{B}/combat/dodge.png")

    c = base_button()
    c.circle(64, 72, 26, (86, 104, 64, 255))
    c.rect(58, 38, 12, 10, DARK)
    c.ring(64, 30, 8, 3, STEEL)
    c.line(48, 62, 80, 62, 3, (52, 66, 38, 255))
    c.save(f"{B}/combat/grenade.png")

    c = base_button()
    c.line(36, 50, 82, 50, 6, GOLD); chevron(c, 88, 44, True, GOLD, 0)  # shaft
    c.rect(84, 40, 6, 20, GOLD)
    c.rect(78, 44, 14, 12, GOLD)
    c.line(92, 78, 46, 78, 6, STEEL)
    c.rect(38, 68, 6, 20, STEEL)
    c.rect(34, 72, 14, 12, STEEL)
    c.save(f"{B}/combat/swap_weapon.png")

    # ---- world-interact category --------------------------------------------
    c = base_button()
    c.rect(38, 58, 52, 34, (150, 110, 60, 255))          # crate/box
    c.rect(34, 46, 60, 14, (176, 132, 74, 255))
    c.line(64, 46, 64, 92, 3, (110, 80, 44, 255))
    c.save(f"{B}/world/interact.png")

    c = base_button()
    c.rect(42, 52, 44, 40, (170, 120, 70, 255))
    c.rect(42, 52, 44, 10, GOLD)
    c.circle(64, 76, 8, GOLD)
    c.ring(64, 76, 8, 2, (120, 90, 40, 255))
    c.rect(62, 70, 4, 12, (120, 90, 40, 255))
    c.save(f"{B}/world/loot.png")

    c = base_button()
    c.rect(40, 62, 48, 26, (140, 160, 180, 255))         # car body
    c.rect(50, 44, 28, 20, (120, 145, 170, 255))
    c.circle(52, 90, 8, DARK); c.circle(76, 90, 8, DARK)
    c.rect(82, 52, 10, 6, GOLD)
    c.save(f"{B}/world/enter_vehicle.png")

    c = base_button()
    c.rect(30, 62, 44, 26, (140, 160, 180, 255))
    c.rect(40, 44, 24, 20, (120, 145, 170, 255))
    c.circle(43, 90, 8, DARK); c.circle(64, 90, 8, DARK)
    c.line(78, 64, 100, 64, 5, GOLD)
    c.rect(92, 54, 5, 20, GOLD); c.rect(90, 62, 12, 4, GOLD)
    c.save(f"{B}/world/exit_vehicle.png")

    c = base_button()
    c.rect(42, 66, 44, 26, (150, 110, 60, 255))
    c.line(64, 28, 64, 56, 6, GOLD)
    c.rect(54, 52, 20, 5, GOLD); c.rect(58, 48, 12, 10, GOLD)
    c.save(f"{B}/world/pickup_prop.png")

    c = base_button()
    c.circle(64, 64, 18, STEEL)
    for dx, dy in [(0, -26), (0, 26), (-26, 0), (26, 0), (-19, -19), (19, 19), (-19, 19), (19, -19)]:
        c.rect(64 + dx - 5, 64 + dy - 5, 10, 10, STEEL)
    c.circle(64, 64, 8, (52, 74, 96, 255))
    c.save(f"{B}/world/craft_mod.png")

    c = base_button()
    c.line(44, 84, 78, 50, 7, GOLD)                      # wrench
    c.ring(84, 42, 12, 6, GOLD)
    c.line(52, 76, 76, 52, 3, (150, 110, 40, 255))
    c.save(f"{B}/world/repair_kit.png")

    # ---- vehicle HUD category ------------------------------------------------
    c = base_button()
    chevron(c, 64, 40, True, GREEN, 22)
    chevron(c, 64, 66, True, GREEN, 22)
    c.save(f"{B}/vehicle/gas.png")

    c = base_button()
    chevron(c, 64, 62, False, RED, 22)
    chevron(c, 64, 36, False, RED, 22)
    c.save(f"{B}/vehicle/brake.png")

    c = base_button()
    for a in range(0, 270, 6):
        r = math.radians(a)
        c.circle(64 + 26 * math.cos(r), 64 + 26 * math.sin(r), 4, GOLD)
    c.rect(88, 58, 6, 14, GOLD); c.rect(84, 64, 14, 6, GOLD)
    c.save(f"{B}/vehicle/drift.png")

    # ---- HUD slots -------------------------------------------------------------
    c = base_button()
    c.rect(38, 44, 52, 40, WHITE)                        # medkit
    c.rect(54, 32, 20, 12, STEEL)
    c.rect(58, 54, 12, 24, RED); c.rect(50, 62, 28, 8, RED)
    c.save(f"{B}/hud/heal.png")

    c = base_button()
    c.rect(48, 38, 12, 52, WHITE); c.rect(68, 38, 12, 52, WHITE)
    c.save(f"{B}/hud/pause.png")

    c = Canvas(128, 128)
    c.rect(14, 14, 100, 100, (36, 54, 74, 170))
    for (x, y, w, h) in [(14, 14, 100, 5), (14, 109, 100, 5), (14, 14, 5, 100), (109, 14, 5, 100)]:
        c.rect(x, y, w, h, SLATE_LIGHT)
    c.save(f"{B}/hud/weapon_slot.png")

    c = base_button()
    c.rect(42, 34, 10, 60, GOLD); c.rect(58, 34, 10, 60, GOLD); c.rect(74, 34, 10, 60, GOLD)
    c.save(f"{B}/hud/ammo.png")

    print("button PNGs written")


def make_icons():
    sizes = {"mipmap-mdpi": 48, "mipmap-hdpi": 72, "mipmap-xhdpi": 96,
             "mipmap-xxhdpi": 144, "mipmap-xxxhdpi": 192}
    for folder, s in sizes.items():
        c = Canvas(s, s)
        c.rect(0, 0, s, s, (16, 32, 52, 255))
        rng = random.Random(42)
        x = int(s * 0.08)
        while x < s * 0.85:
            bw = int(s * rng.uniform(0.12, 0.2))
            bh = int(s * rng.uniform(0.35, 0.75))
            tone = rng.choice([(36, 60, 88), (48, 74, 104), (28, 50, 76)])
            c.rect(x, s - bh, bw, bh, tone + (255,))
            for wy in range(s - bh + 4, s - 5, max(3, s // 16)):
                for wx in range(x + 3, x + bw - 3, max(3, s // 14)):
                    if rng.random() < 0.55:
                        c.rect(wx, wy, max(2, s // 28), max(2, s // 36), (232, 200, 110, 255))
            x += bw + int(s * 0.03)
        c.rect(0, s - int(s * 0.12), s, int(s * 0.12), (214, 74, 74, 255))
        c.save(os.path.join(ROOT, "android_res", folder, "ic_launcher.png"))
    print("launcher icons written")


SR = 22050


def write_wav(path, samples):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    frames = b"".join(struct.pack("<h", max(-32767, min(32767, int(s * 32767))))
                       for s in samples)
    with wave.open(path, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
        w.writeframes(frames)


def tone(dur, fn, vol=0.7):
    return [fn(i / SR) * vol * (1 - i / (SR * dur)) ** 0.6
            for i in range(int(SR * dur))]


def make_audio():
    S = os.path.join(ROOT, "assets", "sfx")
    rng = random.Random(7)
    noise = [rng.uniform(-1, 1) for _ in range(SR)]

    write_wav(f"{S}/ui_click.wav", tone(0.07, lambda t: math.sin(2 * math.pi * 880 * t), 0.5))
    write_wav(f"{S}/pickup.wav", tone(0.16, lambda t: math.sin(2 * math.pi * (660 if t < 0.08 else 990) * t), 0.5))
    write_wav(f"{S}/coin.wav", tone(0.22, lambda t: math.sin(2 * math.pi * (1318 if t < 0.11 else 1760) * t), 0.45))

    def lp(seq, k):
        out, acc = [], 0.0
        for v in seq:
            acc += k * (v - acc)
            out.append(acc)
        return out

    gun = lp([n * (1 - i / (SR * 0.2)) ** 2 for i, n in enumerate(noise[:int(SR * 0.2)])], 0.55)
    write_wav(f"{S}/shoot.wav", [v * 1.6 for v in gun])
    big = lp([noise[RNG_I] * (1 - RNG_I / (SR * 0.45)) ** 1.6 for RNG_I in range(int(SR * 0.45))], 0.38)
    write_wav(f"{S}/shoot_big.wav", [v * 1.9 for v in big])
    boom_src = lp(noise[:int(SR * 0.9)], 0.10)
    write_wav(f"{S}/explosion.wav",
              [(v * (1 - i / (SR * 0.9)) ** 1.4 * 2.2 + math.sin(2 * math.pi * 46 * i / SR) * (1 - i / (SR * 0.9)) * 0.5)
               for i, v in enumerate(boom_src)])
    write_wav(f"{S}/hit.wav", [math.sin(2 * math.pi * 130 * i / SR) * (1 - i / (SR * 0.14)) ** 1.5 * 0.9
                               + noise[i] * (1 - i / (SR * 0.14)) * 0.3 for i in range(int(SR * 0.14))])
    write_wav(f"{S}/swing.wav", [noise[i] * math.sin(math.pi * i / (SR * 0.16)) ** 2 * 0.5
                                 for i in range(int(SR * 0.16))])
    write_wav(f"{S}/hurt.wav", tone(0.2, lambda t: math.sin(2 * math.pi * (220 - 500 * t) * t), 0.6))
    rel = []
    for start in (0.0, 0.09, 0.2):
        for i in range(int(SR * 0.05)):
            t = i / SR
            rel.append(math.sin(2 * math.pi * 1400 * t) * math.exp(-t * 60) * 0.6)
        rel += [0.0] * int(SR * 0.04)
    write_wav(f"{S}/reload.wav", rel)
    write_wav(f"{S}/throw.wav", tone(0.18, lambda t: math.sin(2 * math.pi * (300 + 900 * t) * t) * 0.3, 0.6))
    write_wav(f"{S}/cash.wav", tone(0.3, lambda t: math.sin(2 * math.pi * (1046 if t < 0.1 else 1568 if t < 0.2 else 2093) * t), 0.4))
    write_wav(f"{S}/levelup.wav", tone(0.5, lambda t: math.sin(2 * math.pi * (523, 659, 784, 1046)[min(3, int(t * 8))] * t), 0.5))

    # Music: 16 s loop, Am - F - C - G arpeggio with soft bass.
    chords = [[110.0, 220.0, 261.63, 329.63], [87.31, 174.61, 220.0, 261.63],
              [130.81, 196.0, 261.63, 329.63], [98.0, 196.0, 246.94, 293.66]]
    total = []
    step = SR // 2
    for block in range(32):
        chord = chords[(block // 4) % 4]
        for i in range(step):
            t = i / SR
            f = chord[1 + (block % 3)]
            v = math.sin(2 * math.pi * f * t) * 0.16
            v += math.sin(2 * math.pi * chord[0] * t) * 0.13
            v *= min(1.0, t * 30) * (0.75 + 0.25 * math.cos(2 * math.pi * i / step))
            total.append(v * 0.7)
    write_wav(os.path.join(ROOT, "assets", "music", "music_loop.wav"), total)
    print("audio written")


if __name__ == "__main__":
    make_buttons()
    make_icons()
    make_audio()
