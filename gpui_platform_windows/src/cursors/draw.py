"""Desenha `hand_open.cur` e `hand_closed.cur` (Pillow): `python draw.py`.

Tudo numa grade de 32 x 32, o cursor do Windows a 100%. Cada dedo é um traço de
ponta redonda; a palma, um contorno de curvas. O preto vai por baixo, meio
contorno mais largo, e o branco por cima.
"""
import io
import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw

GRID = 32
SIZES = [32, 40, 48, 64, 80, 96, 128]
HOTSPOT = (16, 16)
OUTLINE = 1.15
OVERSAMPLE = 16

OPEN = {
    "fingers": [
        [(11.9, 10.4), (12.5, 17.5)],
        [(15.4, 8.5), (15.5, 17)],
        [(18.95, 9.3), (18.6, 17)],
        [(22.2, 12.3), (21.7, 18)],
        [(8.7, 16.9), (12.2, 21.2)],
    ],
    "palm": [
        (11.2, 16), ("c", (11.2, 18), (10.4, 18.6), (11.4, 20.6)),
        ("c", (12.6, 22.8), (13.2, 23.2), (13.2, 25)), (21, 25),
        ("c", (21, 23), (23.4, 21.6), (23.4, 17.6)), (23, 15.6),
    ],
}
CLOSED = {
    "fingers": [
        [(11.9, 14.2), (12.2, 18)],
        [(15.3, 13.4), (15.4, 18)],
        [(18.7, 13.7), (18.6, 18)],
        [(21.9, 14.9), (21.7, 18)],
        [(9.9, 18), (12.2, 20.6)],
    ],
    "palm": [
        (10.9, 17), ("c", (10.6, 18), (10.2, 19.6), (11.4, 21)),
        ("c", (12.8, 22.6), (13.2, 23.2), (13.2, 25)), (21, 25),
        ("c", (21, 23), (23.3, 21.6), (23.3, 18.4)), (23.1, 16.6),
    ],
}
FINGER = 2.35


def flatten(path):
    points = [path[0]]
    for step in path[1:]:
        if step[0] != "c":
            points.append(step)
            continue
        a, (_, b, c, d) = points[-1], step
        for i in range(1, 25):
            t = i / 24
            u = 1 - t
            points.append(tuple(
                u**3 * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c[k] + t**3 * d[k]
                for k in (0, 1)))
    return points


def stroke(draw, points, width, scale):
    half = width / 2 * scale
    points = [(x * scale, y * scale) for x, y in points]
    draw.line(points, fill=255, width=round(half * 2))
    for x, y in points:
        draw.ellipse((x - half, y - half, x + half, y + half), fill=255)


def render(hand, size):
    side = size * OVERSAMPLE
    scale = side / GRID
    palm = flatten(hand["palm"])
    masks = []
    for grow in (OUTLINE, 0):
        mask = Image.new("L", (side, side))
        draw = ImageDraw.Draw(mask)
        draw.polygon([(x * scale, y * scale) for x, y in palm], fill=255)
        if grow:
            stroke(draw, palm + palm[:1], grow * 2, scale)
        for finger in hand["fingers"]:
            stroke(draw, finger, FINGER + grow * 2, scale)
        masks.append(mask.resize((size, size), Image.Resampling.BOX))
    dark, light = masks
    # A cor é a mistura do branco com o preto, sem a cobertura (alfa comum).
    level = Image.new("L", (size, size))
    level.putdata([min(255, l * 255 // d) if d else 0
                   for d, l in zip(dark.tobytes(), light.tobytes())])
    return Image.merge("RGBA", (level, level, level, dark))


def cursor(hand):
    images = []
    for size in SIZES:
        data = io.BytesIO()
        render(hand, size).save(data, "PNG", optimize=True)
        images.append((size, data.getvalue()))
    head = struct.pack("<HHH", 0, 2, len(images))
    offset = 6 + 16 * len(images)
    for size, data in images:
        x, y = (round(v * size / GRID) for v in HOTSPOT)
        head += struct.pack("<BBBBHHII", size, size, 0, 0, x, y, len(data), offset)
        offset += len(data)
    return head + b"".join(data for _, data in images)


if __name__ == "__main__":
    here = Path(__file__).parent
    for name, hand in (("hand_open", OPEN), ("hand_closed", CLOSED)):
        (here / f"{name}.cur").write_bytes(cursor(hand))
    if len(sys.argv) > 1:
        sheet = Image.new("RGB", (1180, 640), "#ffffff")
        ImageDraw.Draw(sheet).rectangle((0, 320, 1180, 640), fill="#1c1c1c")
        for row in (0, 320):
            x = 0
            for hand in (OPEN, CLOSED):
                big = render(hand, 256)
                sheet.paste(big, (x, row + 20), big)
                small = render(hand, 32).resize((192, 192), Image.Resampling.NEAREST)
                sheet.paste(small, (x + 256, row + 60), small)
                for i, size in enumerate((32, 48, 64)):
                    one = render(hand, size)
                    sheet.paste(one, (x + 460, row + 40 + i * 70), one)
                x += 590
        sheet.save(sys.argv[1])
