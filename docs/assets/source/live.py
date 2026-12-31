"""Joins rendered frames into an animated WebP: live.py <folder of PNG frames> <frames a second> <output>.

Encoders of animated WebP leave out changes too faint for them, which turns a slow glow into a grid of
blocks. Here every frame stores the whole rectangle that changed since the last one. Needs Pillow.
"""

import io
import struct
import sys
from pathlib import Path

from PIL import Image, ImageChops

QUALITY = 86
KEEP_BELOW = 1  # `blend` flag: a frame replaces the pixels under it


def chunk(name: bytes, body: bytes) -> bytes:
    return name + struct.pack("<I", len(body)) + body + b"\0" * (len(body) % 2)


def number(value: int) -> bytes:
    return struct.pack("<I", value)[:3]


def picture(image: Image.Image) -> bytes:
    """The image's own chunks, without the file header and the extended one."""
    file = io.BytesIO()
    image.save(file, "WEBP", quality=QUALITY, method=6)
    data, at, kept = file.getvalue(), 12, b""
    while at < len(data):
        size = struct.unpack("<I", data[at + 4 : at + 8])[0]
        end = at + 8 + size + size % 2
        if data[at : at + 4] != b"VP8X":
            kept += data[at:end]
        at = end
    return kept


def changed(image: Image.Image, before: Image.Image | None) -> tuple[int, int, int, int] | None:
    if before is None:
        return (0, 0, *image.size)
    box = ImageChops.difference(image.convert("RGB"), before.convert("RGB")).getbbox()
    # Offsets in the file are halved, so they must be even.
    return box and (box[0] & ~1, box[1] & ~1, box[2], box[3])


def join(folder: Path, rate: int, output: Path) -> None:
    frames: list[list] = []
    before = None
    for path in sorted(folder.glob("[0-9]*.png")):
        image = Image.open(path).convert("RGBA")
        box = changed(image, before)
        if box:
            frames.append([box, picture(image.crop(box)), 0])
        frames[-1][2] += round(1000 / rate)
        before = image
    width, height = before.size
    body = chunk(b"VP8X", bytes([0x12, 0, 0, 0]) + number(width - 1) + number(height - 1))
    body += chunk(b"ANIM", bytes(6))
    for (left, top, right, bottom), data, duration in frames:
        head = number(left // 2) + number(top // 2) + number(right - left - 1) + number(bottom - top - 1)
        body += chunk(b"ANMF", head + number(duration) + bytes([KEEP_BELOW << 1]) + data)
    output.write_bytes(b"RIFF" + struct.pack("<I", len(body) + 4) + b"WEBP" + body)


if __name__ == "__main__":
    join(Path(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3]))
