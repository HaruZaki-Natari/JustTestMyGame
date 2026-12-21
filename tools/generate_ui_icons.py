#!/usr/bin/env python3
"""Generate original transparent pixel-art UI icons; no external images are used."""
from pathlib import Path
import math
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "ui" / "buttons"
SIZE = 64
SCALE = 2
TRANSPARENT = (0, 0, 0, 0)
DARK = (12, 25, 42, 255)
STEEL = ( seventy := 70, 111, 139, 255)
STEEL_LIGHT = (126, 174, 194, 255)
CYAN = (91, 211, 229, 255)
GOLD = (238, 184, 85, 255)
WHITE = (224, 241, 244, 255)
SKIN = (190, 126, 82, 255)
RED = (218, 77, 83, 255)
GREEN = ( ninety := 90, 155, 105, 255)
BROWN = (145, 94, 53, 255)


def canvas():
    return [[TRANSPARENT for _ in range(SIZE)] for _ in range(SIZE)]


def rect(im, x0, y0, x1, y1, color):
    for y in range(max(0, int(y0)), min(SIZE, int(y1))):
        for x in range(max(0, int(x0)), min(SIZE, int(x1))):
            im[y][x] = color


def circle(im, cx, cy, radius, color, inner=0):
    for y in range(SIZE):
        for x in range(SIZE):
            d = (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2
            if inner * inner <= d <= radius * radius:
                im[y][x] = color


def line(im, x0, y0, x1, y1, color, width=2):
    steps = max(1, int(max(abs(x1 - x0), abs(y1 - y0)) * 2))
    for i in range(steps + 1):
        t = i / steps
        x = x0 + (x1 - x0) * t
        y = y0 + (y1 - y0) * t
        rect(im, x - width / 2, y - width / 2, x + width / 2 + 1, y + width / 2 + 1, color)


def arc(im, cx, cy, radius, start, end, color, width=2):
        steps = max(8, int(abs(end - start) * radius))
        for i in range(steps + 1):
            a = start + (end - start) * i / steps
            x = cx + math.cos(a) * radius
            y = cy + math.sin(a) * radius
            rect(im, x - width / 2, y - width / 2, x + width / 2 + 1, y + width / 2 + 1, color)


def base(im):
    circle(im, 32, 32, 30, DARK)
    circle(im, 32, 32, 27, STEEL)
    circle(im, 32, 32, 23, (42, 70, 94, 255))
    arc(im, 32, 32, 26, math.pi * 1.05, math.pi * 1.75, STEEL_LIGHT, 2)


def arrow(im, x0, y0, x1, y1, color=CYAN, width=3):
    line(im, x0, y0, x1, y1, color, width)
    angle = math.atan2(y1 - y0, x1 - x0)
    for delta in (2.45, -2.45):
        line(im, x1, y1, x1 + math.cos(angle + delta) * 8, y1 + math.sin(angle + delta) * 8, color, width)


def joystick(im, right=False):
    base(im)
    for x, y in ((32, 10), (32, 54), (10, 32), (54, 32)):
        arrow(im, 32 + (x - 32) * 0.55, 32 + (y - 32) * 0.55, x, y, STEEL_LIGHT, 2)
    circle(im, 32, 32, 12, DARK)
    circle(im, 32, 32, 9, CYAN if right else STEEL_LIGHT)
    circle(im, 29, 29, 3, WHITE)


def icon_attack(im):
    base(im)
    rect(im, 17, 25, 29, 40, DARK)
    rect(im, 35, 25, 47, 40, DARK)
    rect(im, 19, 23, 28, 36, SKIN)
    rect(im, 36, 23, 45, 36, SKIN)
    line(im, 20, 24, 27, 24, WHITE, 2)
    line(im, 37, 24, 44, 24, WHITE, 2)


def icon_bat(im):
    base(im)
    line(im, 18, 47, 45, 17, DARK, 8)
    line(im, 18, 47, 45, 17, BROWN, 5)
    line(im, 23, 42, 42, 20, GOLD, 2)
    rect(im, 14, 43, 22, 51, DARK)


def icon_grenade(im):
    base(im)
    circle(im, 32, 36, 14, DARK)
    circle(im, 32, 36, 11, GREEN)
    rect(im, 26, 17, 38, 24, DARK)
    rect(im, 28, 18, 36, 22, STEEL_LIGHT)
    arc(im, 39, 19, 8, -1.4, 0.8, GOLD, 2)
    line(im, 25, 32, 39, 32, STEEL_LIGHT, 2)


def icon_reload(im):
    base(im)
    arc(im, 32, 32, 16, -2.6, 1.7, CYAN, 4)
    arrow(im, 44, 17, 49, 25, CYAN, 3)
    rect(im, 28, 27, 36, 37, WHITE)


def icon_swap(im):
    base(im)
    arrow(im, 15, 24, 48, 24, CYAN, 3)
    arrow(im, 49, 41, 16, 41, GOLD, 3)


def icon_dodge(im):
    base(im)
    circle(im, 36, 17, 5, SKIN)
    line(im, 34, 23, 27, 35, WHITE, 4)
    line(im, 28, 34, 17, 43, CYAN, 4)
    line(im, 28, 34, 40, 43, CYAN, 4)
    line(im, 31, 26, 45, 30, WHITE, 3)
    arc(im, 30, 34, 23, 2.8, 4.8, GOLD, 2)


def icon_interact(im):
    base(im)
    rect(im, 18, 29, 43, 45, DARK)
    rect(im, 21, 32, 40, 42, BROWN)
    rect(im, 25, 17, 39, 33, SKIN)
    rect(im, 20, 23, 29, 31, SKIN)
    line(im, 27, 19, 37, 19, WHITE, 2)


def icon_loot(im):
    base(im)
    rect(im, 15, 25, 49, 47, DARK)
    rect(im, 18, 28, 46, 44, BROWN)
    rect(im, 15, 22, 49, 29, GOLD)
    rect(im, 28, 29, 36, 36, DARK)
    circle(im, 32, 32, 2, WHITE)


def icon_vehicle(im):
    base(im)
    rect(im, 11, 25, 53, 43, DARK)
    rect(im, 15, 27, 49, 39, CYAN)
    rect(im, 23, 18, 42, 29, DARK)
    rect(im, 26, 20, 39, 27, STEEL_LIGHT)
    circle(im, 20, 43, 6, DARK)
    circle(im, 44, 43, 6, DARK)
    circle(im, 20, 43, 3, STEEL_LIGHT)
    circle(im, 44, 43, 3, STEEL_LIGHT)


def icon_exit(im):
    base(im)
    rect(im, 17, 14, 36, 50, DARK)
    rect(im, 20, 17, 33, 47, BROWN)
    circle(im, 29, 32, 2, GOLD)
    arrow(im, 37, 32, 53, 32, CYAN, 3)


def icon_repair(im):
    base(im)
    line(im, 18, 46, 43, 19, DARK, 9)
    line(im, 18, 46, 43, 19, STEEL_LIGHT, 5)
    circle(im, 45, 17, 9, DARK)
    circle(im, 45, 17, 5, (42, 70, 94, 255))
    line(im, 14, 42, 22, 50, GOLD, 3)


def icon_throttle(im):
    base(im)
    rect(im, 22, 27, 42, 49, DARK)
    rect(im, 25, 30, 39, 46, STEEL_LIGHT)
    arrow(im, 32, 43, 32, 15, CYAN, 3)


def icon_brake(im):
    base(im)
    rect(im, 20, 25, 44, 49, DARK)
    rect(im, 23, 28, 41, 46, RED)
    line(im, 25, 32, 39, 32, WHITE, 3)
    line(im, 25, 40, 39, 40, WHITE, 3)


def icon_drift(im):
    base(im)
    arc(im, 31, 33, 17, -2.7, 1.4, CYAN, 4)
    arrow(im, 44, 20, 49, 29, GOLD, 3)
    line(im, 17, 45, 29, 45, WHITE, 3)
    line(im, 14, 51, 25, 51, STEEL_LIGHT, 2)


def icon_ram(im):
    icon_vehicle(im)
    line(im, 8, 17, 17, 24, GOLD, 3)
    line(im, 7, 29, 16, 29, GOLD, 3)
    line(im, 9, 40, 17, 35, GOLD, 3)


def icon_weapon(im):
    base(im)
    rect(im, 13, 25, 48, 33, DARK)
    rect(im, 17, 27, 45, 31, STEEL_LIGHT)
    rect(im, 26, 32, 35, 45, DARK)
    rect(im, 29, 33, 33, 42, BROWN)
    rect(im, 43, 22, 51, 27, CYAN)


def icon_heal(im):
    base(im)
    rect(im, 15, 20, 49, 48, DARK)
    rect(im, 18, 23, 46, 45, WHITE)
    rect(im, 28, 26, 36, 42, RED)
    rect(im, 22, 31, 42, 37, RED)
    rect(im, 25, 16, 39, 22, STEEL_LIGHT)


def icon_bag(im):
    base(im)
    rect(im, 18, 22, 46, 49, DARK)
    rect(im, 21, 25, 43, 46, BROWN)
    arc(im, 32, 24, 10, math.pi, math.tau, GOLD, 3)
    rect(im, 27, 33, 37, 39, GOLD)


def icon_pause(im):
    base(im)
    rect(im, 21, 18, 28, 46, WHITE)
    rect(im, 36, 18, 43, 46, WHITE)


def icon_event(im):
    base(im)
    rect(im, 28, 14, 36, 36, GOLD)
    rect(im, 28, 41, 36, 49, GOLD)
    circle(im, 32, 32, 23, GOLD, 21)


def icon_medkit(im):
    icon_heal(im)


def write_png(path, im):
    raw = bytearray()
    for row in im:
        raw.append(0)
        for pixel in row:
            raw.extend(pixel)
    # Nearest-neighbor upscale keeps the pixel-art edges crisp.
    scaled = bytearray()
    for y in range(SIZE * SCALE):
        scaled.append(0)
        source_row = im[y // SCALE]
        for x in range(SIZE * SCALE):
            scaled.extend(source_row[x // SCALE])
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff)
    png = b'\x89PNG\r\n\x1a\n'
    png += chunk(b'IHDR', struct.pack('>IIBBBBB', SIZE * SCALE, SIZE * SCALE, 8, 6, 0, 0, 0))
    png += chunk(b'IDAT', zlib.compress(bytes(scaled), 9))
    png += chunk(b'IEND', b'')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def main():
    groups = {
        'Joysticks': {'left_joystick': lambda im: joystick(im), 'right_joystick': lambda im: joystick(im, True)},
        'Combat': {
            'attack': icon_attack, 'bat': icon_bat, 'grenade': icon_grenade,
            'reload': icon_reload, 'swap': icon_swap, 'dodge': icon_dodge,
        },
        'World Interact': {
            'interact': icon_interact, 'loot': icon_loot, 'vehicle': icon_vehicle,
            'exit': icon_exit, 'repair': icon_repair,
        },
        'Vehicle HUD': {
            'throttle': icon_throttle, 'brake': icon_brake, 'drift': icon_drift,
            'ram': icon_ram, 'vehicle': icon_vehicle,
        },
        'HUD Slots': {
            'weapon': icon_weapon, 'heal': icon_heal, 'medkit': icon_medkit,
            'bag': icon_bag, 'pause': icon_pause, 'event': icon_event,
        },
    }
    for category, icons in groups.items():
        for name, painter in icons.items():
            im = canvas()
            painter(im)
            write_png(OUT / category / (name + '.png'), im)
    print(f'Generated {sum(len(v) for v in groups.values())} original RGBA icons in {OUT}')


if __name__ == '__main__':
    main()
