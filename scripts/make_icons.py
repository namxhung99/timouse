#!/usr/bin/env python3
"""Draws the TiMouse icons with no third-party packages.

Writes assets/icon.png (1024), assets/icon.ico (Windows) and assets/tray.rgba (menu bar).
"""
import struct
import zlib
from pathlib import Path

ASSETS = Path(__file__).resolve().parent.parent / "assets"


def rounded(x, y, cx, cy, hw, hh, r):
    """Signed distance to a rounded rectangle; negative inside."""
    qx, qy = abs(x - cx) - hw + r, abs(y - cy) - hh + r
    return (max(qx, 0) ** 2 + max(qy, 0) ** 2) ** 0.5 + min(max(qx, qy), 0) - r


def cover(d, px):
    return max(0.0, min(1.0, 0.5 - d / px))


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def app_pixel(x, y, px):
    base = cover(rounded(x, y, .5, .5, .41, .41, .19), px)
    color = mix((124, 92, 255), (34, 211, 238), max(0, min(1, (x + y - .18) / 1.64)))
    body = cover(rounded(x, y, .5, .515, .17, .27, .17), px)
    color = mix(color, (255, 255, 255), body)
    wheel = cover(rounded(x, y, .5, .375, .028, .075, .028), px)
    color = mix(color, (108, 85, 240), wheel)
    return (*color, 255 * base)


def tray_pixel(x, y, px):
    """Black with alpha: macOS tints it to match the menu bar."""
    outline = abs(rounded(x, y, .5, .5, .26, .40, .26)) - .045
    wheel = rounded(x, y, .5, .34, .045, .11, .045)
    return (0, 0, 0, 255 * max(cover(outline, px), cover(wheel, px)))


def render(size, shader):
    px = 1 / size
    out = bytearray()
    for j in range(size):
        for i in range(size):
            out += bytes(round(v) for v in shader((i + .5) * px, (j + .5) * px, px))
    return bytes(out)


def png(size, rgba):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    rows = b"".join(b"\0" + rgba[y * size * 4:(y + 1) * size * 4] for y in range(size))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def ico(sizes):
    images = [png(s, render(s, app_pixel)) for s in sizes]
    offset = 6 + 16 * len(sizes)
    head = struct.pack("<HHH", 0, 1, len(sizes))
    for size, data in zip(sizes, images):
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return head + b"".join(images)


ASSETS.mkdir(exist_ok=True)
(ASSETS / "icon.png").write_bytes(png(1024, render(1024, app_pixel)))
(ASSETS / "icon.ico").write_bytes(ico([16, 32, 48, 256]))
(ASSETS / "tray.rgba").write_bytes(render(44, tray_pixel))
print("icons written to", ASSETS)
