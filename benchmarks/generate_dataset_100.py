#!/usr/bin/env python3
"""Deterministic 100-image 24-bit uncompressed BMP dataset generator.

Generates 100 distinct, 16x16-aligned 24-bit BI_RGB BMPs in assets/benchmark_100/:
  - 34 Small  (512x512):   img_001.bmp .. img_034.bmp
  - 33 Medium (1280x960):  img_035.bmp .. img_067.bmp
  - 33 Large  (2048x1536): img_068.bmp .. img_100.bmp
"""

from __future__ import annotations

import os
import random
import struct
from pathlib import Path
from PIL import Image, ImageChops, ImageEnhance, ImageOps

SEED = 42
ROOT_DIR = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT_DIR / "assets" / "bmp_source"
OUT_DIR = ROOT_DIR / "assets" / "benchmark_100"

STRATA = [
    ("small", 34, (512, 512), ["cano.bmp", "colors.bmp", "sorvete.bmp", "paisagem2.bmp", "lago2.bmp"]),
    ("medium", 33, (1280, 960), ["sorvete.bmp", "paisagem2.bmp", "lago2.bmp"]),
    ("large", 33, (2048, 1536), ["paisagem2.bmp", "lago2.bmp"]),
]


def make_synthetic_pattern(width: int, height: int, variant: int, rng: random.Random) -> Image.Image:
    """Create a fast synthetic frequency/edge gradient RGB image using Pillow C primitives."""
    lin_v = Image.linear_gradient("L").resize((width, height), Image.Resampling.BILINEAR)
    lin_h = lin_v.transpose(Image.Transpose.ROTATE_90).resize((width, height), Image.Resampling.BILINEAR)
    rad = Image.radial_gradient("L").resize((width, height), Image.Resampling.BILINEAR)

    if variant % 3 == 0:
        r, g, b = lin_v, lin_h, rad
    elif variant % 3 == 1:
        r = ImageChops.difference(lin_v, lin_h)
        g = rad
        b = ImageOps.invert(lin_v)
    else:
        # High-frequency checkerboard / stripe edge pattern via small tile
        tile_w = rng.choice([8, 16, 32])
        tile = Image.new("L", (tile_w * 2, tile_w * 2), 30)
        hi = Image.new("L", (tile_w, tile_w), 225)
        tile.paste(hi, (0, 0))
        tile.paste(hi, (tile_w, tile_w))
        r = Image.new("L", (width, height))
        for y in range(0, height, tile_w * 2):
            for x in range(0, width, tile_w * 2):
                r.paste(tile, (x, y))
        g = lin_h
        b = ImageChops.add(lin_v, rad, scale=2.0)

    return Image.merge("RGB", (r, g, b))


def verify_bmp_24bit_uncompressed(path: Path, expected_w: int, expected_h: int) -> None:
    """Validate BI_RGB 24-bit uncompressed BMP header."""
    with path.open("rb") as f:
        hdr = f.read(54)
    if len(hdr) < 54:
        raise ValueError(f"{path}: truncated BMP header")
    bf_type = hdr[0:2]
    bi_width, bi_height = struct.unpack_from("<ii", hdr, 18)
    bi_bit_count = struct.unpack_from("<H", hdr, 28)[0]
    bi_compression = struct.unpack_from("<I", hdr, 30)[0]
    if bf_type != b"BM":
        raise ValueError(f"{path}: invalid bfType {bf_type!r}")
    if bi_bit_count != 24 or bi_compression != 0:
        raise ValueError(f"{path}: expected 24-bit BI_RGB, got bpp={bi_bit_count}, comp={bi_compression}")
    if bi_width != expected_w or abs(bi_height) != expected_h:
        raise ValueError(f"{path}: expected {expected_w}x{expected_h}, got {bi_width}x{abs(bi_height)}")
    if expected_w % 16 != 0 or expected_h % 16 != 0:
        raise ValueError(f"{path}: dimensions {expected_w}x{expected_h} not 16x16 aligned")


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    rng = random.Random(SEED)

    sources: dict[str, Image.Image] = {}
    for name in ["cano.bmp", "colors.bmp", "sorvete.bmp", "paisagem2.bmp", "lago2.bmp"]:
        src_path = SRC_DIR / name
        if not src_path.exists():
            raise FileNotFoundError(f"Missing source BMP: {src_path}")
        sources[name] = Image.open(src_path).convert("RGB")

    idx = 1
    for stratum_name, count, (target_w, target_h), allowed_sources in STRATA:
        for k in range(count):
            src_name = allowed_sources[k % len(allowed_sources)]
            src_img = sources[src_name]
            src_w, src_h = src_img.size

            max_x = max(0, src_w - target_w)
            max_y = max(0, src_h - target_h)
            x0 = rng.randint(0, max_x) if max_x > 0 else 0
            y0 = rng.randint(0, max_y) if max_y > 0 else 0

            crop = src_img.crop((x0, y0, x0 + target_w, y0 + target_h))

            # Apply deterministic geometric & tonal transforms so every image is distinct
            if k % 2 == 1:
                crop = ImageOps.mirror(crop)
            if (k // 2) % 2 == 1:
                crop = ImageOps.flip(crop)
            if target_w == target_h and (k % 4) != 0:
                crop = crop.rotate(90 * (k % 4))

            # Channel permutation on a subset
            if k % 5 == 2:
                r, g, b = crop.split()
                crop = Image.merge("RGB", (g, b, r))
            elif k % 5 == 4:
                r, g, b = crop.split()
                crop = Image.merge("RGB", (b, r, g))

            # Brightness / contrast jitter
            bright = 0.85 + 0.30 * rng.random()
            contrast = 0.85 + 0.30 * rng.random()
            crop = ImageEnhance.Brightness(crop).enhance(bright)
            crop = ImageEnhance.Contrast(crop).enhance(contrast)

            # Blend with synthetic frequency/edge gradient for ~30% of each stratum
            if k % 3 == 0:
                synth = make_synthetic_pattern(target_w, target_h, k + idx, rng)
                alpha = 0.15 + 0.35 * rng.random()
                crop = Image.blend(crop, synth, alpha)

            out_path = OUT_DIR / f"img_{idx:03d}.bmp"
            crop.save(out_path, format="BMP")
            verify_bmp_24bit_uncompressed(out_path, target_w, target_h)
            idx += 1

    print(f"Generated {idx - 1} deterministic 24-bit BI_RGB BMPs in {OUT_DIR}")


if __name__ == "__main__":
    main()
