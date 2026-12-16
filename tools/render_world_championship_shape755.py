#!/usr/bin/env python3
"""Rasterize exported Shape755's three SWF gradients without the SWF runtime.

The SVG's normalized raster crop is 8119x480. Segment bounds and matrix math
come directly from reverse-engineering/export/shapes/755.svg. This creates an
ordinary source-derived PNG for the native renderer; it does not copy a frame
screenshot or modify the original SWF.
"""
from __future__ import annotations

import binascii
import math
import struct
import xml.etree.ElementTree as ET
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "reverse-engineering/export/shapes/755.svg"
OUTPUT = ROOT / "assets/native/shapes/755.png"
SVG_NS = "http://www.w3.org/2000/svg"


def parse_matrix(value: str) -> tuple[float, float, float, float, float, float]:
    values = tuple(float(item.strip()) for item in value.removeprefix("matrix(").removesuffix(")").split(","))
    if len(values) != 6:
        raise ValueError(f"expected SVG matrix, got {value!r}")
    return values  # type: ignore[return-value]


def transform(matrix: tuple[float, float, float, float, float, float], x: float, y: float) -> tuple[float, float]:
    a, b, c, d, e, f = matrix
    return a * x + c * y + e, b * x + d * y + f


def multiply(
    left: tuple[float, float, float, float, float, float],
    right: tuple[float, float, float, float, float, float],
) -> tuple[float, float, float, float, float, float]:
    a, b, c, d, e, f = left
    g, h, i, j, k, l = right
    return (
        a * g + c * h,
        b * g + d * h,
        a * i + c * j,
        b * i + d * j,
        a * k + c * l + e,
        b * k + d * l + f,
    )


def rgb(value: str) -> tuple[int, int, int]:
    value = value.removeprefix("#")
    return tuple(int(value[index : index + 2], 16) for index in (0, 2, 4))  # type: ignore[return-value]


def chunk(kind: bytes, payload: bytes) -> bytes:
    return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", binascii.crc32(kind + payload) & 0xFFFFFFFF)


def write_png(path: Path, width: int, height: int, rows: list[bytes]) -> None:
    raw = b"".join(b"\0" + row for row in rows)
    data = b"\x89PNG\r\n\x1a\n"
    data += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def main() -> None:
    svg = ET.parse(SOURCE).getroot()
    width = math.ceil(float(svg.attrib["width"].removesuffix("px")))
    height = math.ceil(float(svg.attrib["height"].removesuffix("px")))
    group = parse_matrix(svg.find(f"{{{SVG_NS}}}g").attrib["transform"])
    gradients = {}
    for gradient in svg.findall(f".//{{{SVG_NS}}}linearGradient"):
        matrix = parse_matrix(gradient.attrib["gradientTransform"])
        axis_x1 = float(gradient.attrib["x1"])
        axis_x2 = float(gradient.attrib["x2"])
        matrix = multiply(group, matrix)
        start = transform(matrix, axis_x1, 0.0)
        end = transform(matrix, axis_x2, 0.0)
        stops = gradient.findall(f"{{{SVG_NS}}}stop")
        gradients[gradient.attrib["id"]] = (start, end, rgb(stops[0].attrib["stop-color"]), rgb(stops[1].attrib["stop-color"]))

    # Exported path X bounds after the SVG group translation. The three closed
    # paths meet at these source coordinates and retain their own gradient IDs.
    segments = ((0.0, 4005.0, "gradient0"), (4005.0, 8048.8, "gradient2"), (8048.8, float(svg.attrib["width"].removesuffix("px")), "gradient1"))
    rows: list[bytes] = []
    for y in range(height):
        row = bytearray()
        for x in range(width):
            gradient_id = next(name for left, right, name in segments if left <= x + 0.5 < right)
            start, end, color0, color1 = gradients[gradient_id]
            vx, vy = end[0] - start[0], end[1] - start[1]
            denominator = vx * vx + vy * vy
            t = ((x + 0.5 - start[0]) * vx + (y + 0.5 - start[1]) * vy) / denominator
            t = min(1.0, max(0.0, t))
            row.extend(max(0, min(255, math.floor(lo + (hi - lo) * t + 1e-9))) for lo, hi in zip(color0, color1))
            row.append(255)
        rows.append(bytes(row))
    write_png(OUTPUT, width, height, rows)
    print(f"wrote {OUTPUT} ({width}x{height}) from {SOURCE}")


if __name__ == "__main__":
    main()
