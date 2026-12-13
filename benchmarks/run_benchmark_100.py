#!/usr/bin/env python3
"""Paired 100-image benchmark, ablation sweep, PSNR quality sweep, and SVG chart generator."""

from __future__ import annotations

import csv
import json
import math
import os
import platform
import random
import statistics
import subprocess
import time
from pathlib import Path
from PIL import Image, ImageChops

ROOT_DIR = Path(__file__).resolve().parent.parent
DATASET_DIR = ROOT_DIR / "assets" / "benchmark_100"
CANONICAL_DIR = ROOT_DIR / "assets" / "bmp_source"
RESULTS_DIR = ROOT_DIR / "benchmarks" / "results"
CHARTS_DIR = ROOT_DIR / "docs" / "benchmarks"

C_BIN = ROOT_DIR / "legacy_c" / "bin" / "main_bench"
RUST_BIN = ROOT_DIR / "rust_compressor" / "target" / "release" / "jpeg-rust"

TMP_C_BMP = Path("/tmp/bench_c.bmp")
TMP_C_BIN = Path("/tmp/bench_c.bin")
TMP_RS_JPG = Path("/tmp/bench_rs.jpg")

CANONICAL_IMAGES = [
    "cano.bmp",
    "colors.bmp",
    "sorvete.bmp",
    "paisagem2.bmp",
    "lago2.bmp",
]

ABLATION_INDICES = (
    list(range(1, 6))     # 5 small
    + list(range(35, 40)) # 5 medium
    + list(range(68, 73)) # 5 large
)


def stratum_for_index(idx: int) -> str:
    if idx <= 34:
        return "small"
    if idx <= 67:
        return "medium"
    return "large"


def percentile(sorted_vals: list[float], q: float) -> float:
    """Linear-interpolated percentile for q in [0, 100]."""
    n = len(sorted_vals)
    if n == 0:
        raise ValueError("empty sample")
    if n == 1:
        return sorted_vals[0]
    pos = (n - 1) * (q / 100.0)
    lo = math.floor(pos)
    hi = math.ceil(pos)
    if lo == hi:
        return sorted_vals[lo]
    frac = pos - lo
    return sorted_vals[lo] * (1.0 - frac) + sorted_vals[hi] * frac


def compute_stats(vals: list[float]) -> dict[str, float]:
    s = sorted(vals)
    p25 = percentile(s, 25.0)
    p50 = percentile(s, 50.0)
    p75 = percentile(s, 75.0)
    return {
        "n": len(s),
        "mean": statistics.mean(s),
        "std": statistics.stdev(s) if len(s) > 1 else 0.0,
        "min": s[0],
        "p25": p25,
        "p50": p50,
        "p75": p75,
        "iqr": p75 - p25,
        "p95": percentile(s, 95.0),
        "p99": percentile(s, 99.0),
        "max": s[-1],
    }


def geometric_mean(vals: list[float]) -> float:
    return math.exp(sum(math.log(v) for v in vals) / len(vals))


def bootstrap_median_ci(
    vals: list[float], n_resamples: int = 2000, seed: int = 42
) -> dict[str, float]:
    rng = random.Random(seed)
    n = len(vals)
    medians: list[float] = []
    for _ in range(n_resamples):
        sample = [vals[rng.randrange(n)] for _ in range(n)]
        sample.sort()
        medians.append(percentile(sample, 50.0))
    medians.sort()
    return {
        "median": percentile(sorted(vals), 50.0),
        "ci95_low": percentile(medians, 2.5),
        "ci95_high": percentile(medians, 97.5),
        "resamples": n_resamples,
        "seed": seed,
    }


def run_timed(cmd: list[str]) -> float:
    t0 = time.perf_counter_ns()
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    t1 = time.perf_counter_ns()
    return (t1 - t0) / 1_000_000.0


def run_c(img_path: Path, quality: int = 75) -> tuple[float, int]:
    ms = run_timed([str(C_BIN), str(quality), str(img_path), str(TMP_C_BMP), "--encode-only"])
    size = TMP_C_BIN.stat().st_size
    return ms, size


def run_rust(
    img_path: Path,
    quality: int = 75,
    scalar_dct: bool = False,
    threads: int | None = None,
) -> tuple[float, int]:
    cmd = [
        str(RUST_BIN),
        "-i",
        str(img_path),
        "-o",
        str(TMP_RS_JPG),
        "-q",
        str(quality),
        "--quiet",
    ]
    if scalar_dct:
        cmd.append("--scalar-dct")
    if threads is not None:
        cmd.extend(["--threads", str(threads)])
    ms = run_timed(cmd)
    size = TMP_RS_JPG.stat().st_size
    return ms, size


def compute_psnr_rgb(orig_img: Image.Image, dec_img: Image.Image) -> float:
    diff = ImageChops.difference(orig_img, dec_img)
    hist = diff.histogram()
    w, h = orig_img.size
    sum_sq = sum(((i % 256) ** 2) * count for i, count in enumerate(hist))
    mse = sum_sq / (3.0 * w * h)
    if mse == 0.0:
        return float("inf")
    return 10.0 * math.log10((255.0 * 255.0) / mse)


def cleanup_tmp() -> None:
    for p in (TMP_C_BMP, TMP_C_BIN, TMP_RS_JPG):
        if p.exists():
            p.unlink()


# ---------------------------------------------------------------------------
# Pure-Python SVG Chart Builders (High-Contrast Academic Theme)
# ---------------------------------------------------------------------------

def svg_escape(text: str) -> str:
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def render_latency_distribution_svg(summary: dict, out_path: Path) -> None:
    """Stratified C vs Rust latency percentiles (p25, p50, p75, p95) on log10 scale."""
    width, height = 960, 520
    margin_l, margin_r, margin_t, margin_b = 90, 40, 80, 90
    plot_w = width - margin_l - margin_r
    plot_h = height - margin_t - margin_b

    strata = ["small", "medium", "large"]
    labels = ["Small (512x512, N=34)", "Medium (1280x960, N=33)", "Large (2048x1536, N=33)"]

    all_vals = []
    for st in strata:
        all_vals.append(summary["strata"][st]["c_ms"]["p95"])
        all_vals.append(summary["strata"][st]["rust_ms"]["p25"])
    y_min_val = max(1.0, min(all_vals) * 0.7)
    y_max_val = max(all_vals) * 1.35
    log_min = math.log10(y_min_val)
    log_max = math.log10(y_max_val)

    def y_pos(val: float) -> float:
        frac = (math.log10(max(val, 1e-3)) - log_min) / (log_max - log_min)
        return margin_t + plot_h * (1.0 - frac)

    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<rect width="100%" height="100%" fill="#ffffff"/>',
        '<text x="480" y="34" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="700" fill="#111827">C (-O3 --encode-only) vs Rust (SIMD + Rayon) Latency Distribution (q=75, N=100)</text>',
        '<text x="480" y="56" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="12" fill="#4b5563">Boxes show p25–p75 (IQR), horizontal bar shows p50 (median), upper whisker shows p95 (log10 ms)</text>',
    ]

    # Gridlines at nice powers / multiples of 10
    ticks = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000]
    for t in ticks:
        if y_min_val <= t <= y_max_val:
            yp = y_pos(t)
            lines.append(f'<line x1="{margin_l}" y1="{yp:.1f}" x2="{width - margin_r}" y2="{yp:.1f}" stroke="#e5e7eb" stroke-width="1"/>')
            lines.append(f'<text x="{margin_l - 10}" y="{yp + 4:.1f}" text-anchor="end" font-family="monospace" font-size="11" fill="#374151">{t} ms</text>')

    # Axes
    lines.append(f'<line x1="{margin_l}" y1="{margin_t}" x2="{margin_l}" y2="{margin_t + plot_h}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<line x1="{margin_l}" y1="{margin_t + plot_h}" x2="{width - margin_r}" y2="{margin_t + plot_h}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<text x="24" y="{margin_t + plot_h / 2:.1f}" text-anchor="middle" transform="rotate(-90 24 {margin_t + plot_h / 2:.1f})" font-family="system-ui, sans-serif" font-size="12" font-weight="600" fill="#111827">Latency (ms, log scale)</text>')

    group_w = plot_w / len(strata)
    box_w = 46

    for idx, (st, lbl) in enumerate(zip(strata, labels)):
        cx = margin_l + group_w * (idx + 0.5)
        lines.append(f'<text x="{cx:.1f}" y="{margin_t + plot_h + 26}" text-anchor="middle" font-family="system-ui, sans-serif" font-size="12" font-weight="600" fill="#111827">{svg_escape(lbl)}</text>')

        c_stats = summary["strata"][st]["c_ms"]
        r_stats = summary["strata"][st]["rust_ms"]
        sp_med = summary["strata"][st]["speedup"]["p50"]
        lines.append(f'<text x="{cx:.1f}" y="{margin_t + plot_h + 44}" text-anchor="middle" font-family="monospace" font-size="11" fill="#047857">Median speedup: {sp_med:.2f}x</text>')

        series = [
            (cx - 38, c_stats, "#dc2626", "#fecaca", "C"),
            (cx + 38, r_stats, "#1d4ed8", "#bfdbfe", "Rust"),
        ]
        for bx, st_d, stroke_c, fill_c, _ in series:
            y_p95 = y_pos(st_d["p95"])
            y_p75 = y_pos(st_d["p75"])
            y_p50 = y_pos(st_d["p50"])
            y_p25 = y_pos(st_d["p25"])
            y_min = y_pos(st_d["min"])

            # Whiskers (min..p25 and p75..p95)
            lines.append(f'<line x1="{bx:.1f}" y1="{y_p95:.1f}" x2="{bx:.1f}" y2="{y_p75:.1f}" stroke="{stroke_c}" stroke-width="2"/>')
            lines.append(f'<line x1="{bx - 10:.1f}" y1="{y_p95:.1f}" x2="{bx + 10:.1f}" y2="{y_p95:.1f}" stroke="{stroke_c}" stroke-width="2"/>')
            lines.append(f'<line x1="{bx:.1f}" y1="{y_p25:.1f}" x2="{bx:.1f}" y2="{y_min:.1f}" stroke="{stroke_c}" stroke-width="1.5" stroke-dasharray="3,2"/>')
            # IQR Box
            box_h = max(3.0, y_p25 - y_p75)
            lines.append(f'<rect x="{bx - box_w / 2:.1f}" y="{y_p75:.1f}" width="{box_w}" height="{box_h:.1f}" fill="{fill_c}" stroke="{stroke_c}" stroke-width="2" rx="3"/>')
            # Median line
            lines.append(f'<line x1="{bx - box_w / 2:.1f}" y1="{y_p50:.1f}" x2="{bx + box_w / 2:.1f}" y2="{y_p50:.1f}" stroke="{stroke_c}" stroke-width="3"/>')
            # Value label above p95
            lines.append(f'<text x="{bx:.1f}" y="{y_p95 - 6:.1f}" text-anchor="middle" font-family="monospace" font-size="10" fill="{stroke_c}">p50={st_d["p50"]:.1f}</text>')

    # Legend
    leg_x, leg_y = width - 250, margin_t + 10
    lines.append(f'<rect x="{leg_x}" y="{leg_y}" width="200" height="58" fill="#f9fafb" stroke="#d1d5db" rx="4"/>')
    lines.append(f'<rect x="{leg_x + 12}" y="{leg_y + 12}" width="14" height="12" fill="#fecaca" stroke="#dc2626" stroke-width="1.5"/>')
    lines.append(f'<text x="{leg_x + 34}" y="{leg_y + 22}" font-family="system-ui, sans-serif" font-size="11" fill="#111827">Legacy C (-O3 --encode-only)</text>')
    lines.append(f'<rect x="{leg_x + 12}" y="{leg_y + 34}" width="14" height="12" fill="#bfdbfe" stroke="#1d4ed8" stroke-width="1.5"/>')
    lines.append(f'<text x="{leg_x + 34}" y="{leg_y + 44}" font-family="system-ui, sans-serif" font-size="11" fill="#111827">Rust (SIMD + Rayon)</text>')

    lines.append("</svg>")
    out_path.write_text("\n".join(lines), encoding="utf-8")


def render_speedup_and_ablation_svg(summary: dict, out_path: Path) -> None:
    """Two-panel SVG: Left = Paired speedup by stratum; Right = 15-image ablation mean ms."""
    width, height = 980, 480
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<rect width="100%" height="100%" fill="#ffffff"/>',
        '<text x="490" y="32" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="700" fill="#111827">Paired Speedup (N=100) &amp; Optimization Ablation (15 Stratified Images)</text>',
    ]

    # Left panel: Speedup median + IQR bar per stratum + overall
    lx0, ly0, lw, lh = 75, 80, 380, 310
    lines.append(f'<text x="{lx0 + lw / 2:.1f}" y="62" text-anchor="middle" font-family="system-ui, sans-serif" font-size="13" font-weight="600" fill="#1f2937">Paired Speedup (C ms / Rust ms)</text>')

    groups = [
        ("Overall\n(N=100)", summary["overall"]["speedup"], "#047857"),
        ("Small\n(512x512)", summary["strata"]["small"]["speedup"], "#0284c7"),
        ("Medium\n(1280x960)", summary["strata"]["medium"]["speedup"], "#2563eb"),
        ("Large\n(2048x1536)", summary["strata"]["large"]["speedup"], "#4f46e5"),
    ]
    max_sp = max(g[1]["p95"] for g in groups) * 1.15
    bar_step = lw / len(groups)

    for tick in range(0, int(math.ceil(max_sp)) + 1, max(1, int(math.ceil(max_sp / 6)))):
        yp = ly0 + lh * (1.0 - tick / max_sp)
        lines.append(f'<line x1="{lx0}" y1="{yp:.1f}" x2="{lx0 + lw}" y2="{yp:.1f}" stroke="#e5e7eb" stroke-width="1"/>')
        lines.append(f'<text x="{lx0 - 8}" y="{yp + 4:.1f}" text-anchor="end" font-family="monospace" font-size="11" fill="#374151">{tick}x</text>')

    lines.append(f'<line x1="{lx0}" y1="{ly0}" x2="{lx0}" y2="{ly0 + lh}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<line x1="{lx0}" y1="{ly0 + lh}" x2="{lx0 + lw}" y2="{ly0 + lh}" stroke="#111827" stroke-width="1.5"/>')

    for idx, (lbl, st_d, col) in enumerate(groups):
        cx = lx0 + bar_step * (idx + 0.5)
        med = st_d["p50"]
        p25 = st_d["p25"]
        p75 = st_d["p75"]
        y_med = ly0 + lh * (1.0 - med / max_sp)
        y_base = ly0 + lh
        bw = 44
        lines.append(f'<rect x="{cx - bw / 2:.1f}" y="{y_med:.1f}" width="{bw}" height="{y_base - y_med:.1f}" fill="{col}" fill-opacity="0.85" rx="3"/>')
        # IQR whisker
        y_25 = ly0 + lh * (1.0 - p25 / max_sp)
        y_75 = ly0 + lh * (1.0 - p75 / max_sp)
        lines.append(f'<line x1="{cx:.1f}" y1="{y_75:.1f}" x2="{cx:.1f}" y2="{y_25:.1f}" stroke="#111827" stroke-width="2"/>')
        lines.append(f'<line x1="{cx - 7:.1f}" y1="{y_75:.1f}" x2="{cx + 7:.1f}" y2="{y_75:.1f}" stroke="#111827" stroke-width="2"/>')
        lines.append(f'<line x1="{cx - 7:.1f}" y1="{y_25:.1f}" x2="{cx + 7:.1f}" y2="{y_25:.1f}" stroke="#111827" stroke-width="2"/>')
        lines.append(f'<text x="{cx:.1f}" y="{y_75 - 8:.1f}" text-anchor="middle" font-family="monospace" font-size="11" font-weight="700" fill="#111827">{med:.2f}x</text>')
        for li, part in enumerate(lbl.split("\n")):
            lines.append(f'<text x="{cx:.1f}" y="{ly0 + lh + 18 + li * 14}" text-anchor="middle" font-family="system-ui, sans-serif" font-size="11" fill="#111827">{svg_escape(part)}</text>')

    # Right panel: Ablation horizontal bars (mean ms across 15 stratified images)
    rx0, ry0, rw, rh = 550, 80, 390, 310
    lines.append(f'<text x="{rx0 + rw / 2:.1f}" y="62" text-anchor="middle" font-family="system-ui, sans-serif" font-size="13" font-weight="600" fill="#1f2937">Ablation Attribution (Mean ms, 15 Images)</text>')

    abl = summary["ablation_15"]["overall_mean_ms"]
    variants = [
        ("Legacy C (-O3)", abl["c_o3_encode_only"], "#dc2626"),
        ("Rust Scalar (1T)", abl["rust_scalar_1t"], "#f59e0b"),
        ("Rust SIMD (1T)", abl["rust_simd_1t"], "#0284c7"),
        ("Rust SIMD + Rayon", abl["rust_simd_rayon"], "#059669"),
    ]
    max_ms = max(v[1] for v in variants) * 1.18
    row_h = rh / len(variants)

    lines.append(f'<line x1="{rx0}" y1="{ry0}" x2="{rx0}" y2="{ry0 + rh}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<line x1="{rx0}" y1="{ry0 + rh}" x2="{rx0 + rw}" y2="{ry0 + rh}" stroke="#111827" stroke-width="1.5"/>')

    for idx, (lbl, val, col) in enumerate(variants):
        yc = ry0 + row_h * (idx + 0.5)
        bh = 34
        bar_len = (val / max_ms) * (rw - 20)
        lines.append(f'<rect x="{rx0}" y="{yc - bh / 2:.1f}" width="{max(2.0, bar_len):.1f}" height="{bh}" fill="{col}" rx="3"/>')
        lines.append(f'<text x="{rx0 - 8}" y="{yc + 4:.1f}" text-anchor="end" font-family="system-ui, sans-serif" font-size="11" font-weight="600" fill="#111827">{svg_escape(lbl)}</text>')
        sp_vs_c = abl["c_o3_encode_only"] / val if val > 0 else 0.0
        lines.append(f'<text x="{rx0 + bar_len + 8:.1f}" y="{yc + 4:.1f}" font-family="monospace" font-size="11" fill="#111827">{val:.1f} ms ({sp_vs_c:.1f}x)</text>')

    ci = summary["overall"]["speedup_bootstrap_ci95"]
    lines.append(f'<text x="490" y="{height - 18}" text-anchor="middle" font-family="monospace" font-size="11" fill="#4b5563">Overall Median Speedup: {ci["median"]:.2f}x (95% Bootstrap CI: [{ci["ci95_low"]:.2f}x, {ci["ci95_high"]:.2f}x]), Geometric Mean: {summary["overall"]["speedup_geometric_mean"]:.2f}x</text>')
    lines.append("</svg>")
    out_path.write_text("\n".join(lines), encoding="utf-8")


def render_rate_distortion_psnr_svg(psnr_rows: list[dict], out_path: Path) -> None:
    """Rate-distortion SVG: Compression ratio vs PSNR (dB) across q=25, 50, 75."""
    width, height = 900, 500
    ml, mr, mt, mb = 80, 170, 75, 70
    pw, ph = width - ml - mr, height - mt - mb

    ratios = [r["compression_ratio"] for r in psnr_rows]
    psnrs = [r["psnr_db"] for r in psnr_rows]
    x_min, x_max = 0.0, max(ratios) * 1.12
    y_min = math.floor(min(psnrs) - 1.5)
    y_max = math.ceil(max(psnrs) + 1.5)

    def xp(val: float) -> float:
        return ml + (val - x_min) / (x_max - x_min) * pw

    def yp(val: float) -> float:
        return mt + (1.0 - (val - y_min) / (y_max - y_min)) * ph

    palette = {
        "cano.bmp": "#dc2626",
        "colors.bmp": "#d97706",
        "sorvete.bmp": "#059669",
        "paisagem2.bmp": "#2563eb",
        "lago2.bmp": "#7c3aed",
    }

    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<rect width="100%" height="100%" fill="#ffffff"/>',
        '<text x="450" y="34" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="700" fill="#111827">Rate-Distortion Curve: Compression Ratio vs PSNR (q = 25, 50, 75)</text>',
        '<text x="450" y="54" text-anchor="middle" font-family="system-ui, sans-serif" font-size="12" fill="#4b5563">Canonical bmp_source images encoded by jpeg-rust (4:2:0, SIMD) and decoded with Pillow</text>',
    ]

    # Gridlines
    y_step = 2 if (y_max - y_min) <= 14 else 4
    for yv in range(int(y_min), int(y_max) + 1, y_step):
        y_c = yp(yv)
        lines.append(f'<line x1="{ml}" y1="{y_c:.1f}" x2="{ml + pw}" y2="{y_c:.1f}" stroke="#e5e7eb" stroke-width="1"/>')
        lines.append(f'<text x="{ml - 8}" y="{y_c + 4:.1f}" text-anchor="end" font-family="monospace" font-size="11" fill="#374151">{yv} dB</text>')

    x_step = max(5, int(round(x_max / 6 / 5) * 5))
    for xv in range(0, int(math.ceil(x_max)) + 1, x_step):
        x_c = xp(xv)
        lines.append(f'<line x1="{x_c:.1f}" y1="{mt}" x2="{x_c:.1f}" y2="{mt + ph}" stroke="#e5e7eb" stroke-width="1"/>')
        lines.append(f'<text x="{x_c:.1f}" y="{mt + ph + 18}" text-anchor="middle" font-family="monospace" font-size="11" fill="#374151">{xv}x</text>')

    lines.append(f'<line x1="{ml}" y1="{mt}" x2="{ml}" y2="{mt + ph}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<line x1="{ml}" y1="{mt + ph}" x2="{ml + pw}" y2="{mt + ph}" stroke="#111827" stroke-width="1.5"/>')
    lines.append(f'<text x="{ml + pw / 2:.1f}" y="{height - 18}" text-anchor="middle" font-family="system-ui, sans-serif" font-size="12" font-weight="600" fill="#111827">Compression Ratio (Original BMP Bytes / JPEG Bytes)</text>')
    lines.append(f'<text x="22" y="{mt + ph / 2:.1f}" text-anchor="middle" transform="rotate(-90 22 {mt + ph / 2:.1f})" font-family="system-ui, sans-serif" font-size="12" font-weight="600" fill="#111827">PSNR (dB)</text>')

    for img_name in CANONICAL_IMAGES:
        pts = sorted([r for r in psnr_rows if r["image"] == img_name], key=lambda r: r["quality"])
        col = palette[img_name]
        poly_pts = " ".join(f"{xp(p['compression_ratio']):.1f},{yp(p['psnr_db']):.1f}" for p in pts)
        lines.append(f'<polyline fill="none" stroke="{col}" stroke-width="2.5" points="{poly_pts}"/>')
        for p in pts:
            cx, cy = xp(p["compression_ratio"]), yp(p["psnr_db"])
            lines.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="4.5" fill="{col}" stroke="#ffffff" stroke-width="1.5"/>')
            lines.append(f'<text x="{cx + 6:.1f}" y="{cy - 6:.1f}" font-family="monospace" font-size="10" fill="{col}">q{p["quality"]}</text>')

    # Legend
    lx, ly = ml + pw + 18, mt + 10
    lines.append(f'<rect x="{lx}" y="{ly}" width="140" height="126" fill="#f9fafb" stroke="#d1d5db" rx="4"/>')
    for idx, img_name in enumerate(CANONICAL_IMAGES):
        col = palette[img_name]
        iy = ly + 20 + idx * 22
        lines.append(f'<line x1="{lx + 10}" y1="{iy}" x2="{lx + 28}" y2="{iy}" stroke="{col}" stroke-width="3"/>')
        lines.append(f'<text x="{lx + 36}" y="{iy + 4}" font-family="monospace" font-size="11" fill="#111827">{svg_escape(img_name)}</text>')

    lines.append("</svg>")
    out_path.write_text("\n".join(lines), encoding="utf-8")


# ---------------------------------------------------------------------------
# Main Benchmark Orchestration
# ---------------------------------------------------------------------------

def main() -> None:
    if not C_BIN.exists():
        raise FileNotFoundError(f"Missing C binary: {C_BIN}")
    if not RUST_BIN.exists():
        raise FileNotFoundError(f"Missing Rust binary: {RUST_BIN}")

    RESULTS_DIR.mkdir(parents=True, exist_ok=True)
    CHARTS_DIR.mkdir(parents=True, exist_ok=True)

    images = [DATASET_DIR / f"img_{i:03d}.bmp" for i in range(1, 101)]
    for p in images:
        if not p.exists():
            raise FileNotFoundError(f"Missing dataset image: {p} (run make dataset-100)")

    try:
        # 1. Warmup (5 runs, discarded)
        print("Running 5 warmup iterations...")
        for i in range(5):
            run_c(images[i], quality=75)
            run_rust(images[i], quality=75)

        # 2. Paired 100-image benchmark (q=75, alternating order)
        print("Running paired 100-image benchmark (q=75, alternating order)...")
        rows: list[dict] = []
        for idx, img_path in enumerate(images, start=1):
            with Image.open(img_path) as im:
                w, h = im.size
            in_bytes = img_path.stat().st_size
            stratum = stratum_for_index(idx)

            if idx % 2 == 1:
                c_ms, c_bytes = run_c(img_path, quality=75)
                rust_ms, rust_bytes = run_rust(img_path, quality=75)
            else:
                rust_ms, rust_bytes = run_rust(img_path, quality=75)
                c_ms, c_bytes = run_c(img_path, quality=75)

            rows.append({
                "image": img_path.name,
                "stratum": stratum,
                "width": w,
                "height": h,
                "input_bytes": in_bytes,
                "c_ms": round(c_ms, 4),
                "rust_ms": round(rust_ms, 4),
                "speedup": round(c_ms / rust_ms, 4),
                "c_bin_bytes": c_bytes,
                "rust_jpg_bytes": rust_bytes,
            })

        csv_path = RESULTS_DIR / "benchmark_100.csv"
        fieldnames = [
            "image",
            "stratum",
            "width",
            "height",
            "input_bytes",
            "c_ms",
            "rust_ms",
            "speedup",
            "c_bin_bytes",
            "rust_jpg_bytes",
        ]
        with csv_path.open("w", newline="", encoding="utf-8") as f:
            writer = csv.DictWriter(f, fieldnames=fieldnames)
            writer.writeheader()
            writer.writerows(rows)

        # 3. Ablation sweep (15 stratified images)
        print("Running 15-image ablation sweep...")
        ablation_rows: list[dict] = []
        for idx in ABLATION_INDICES:
            img_path = DATASET_DIR / f"img_{idx:03d}.bmp"
            stratum = stratum_for_index(idx)
            c_ms, _ = run_c(img_path, quality=75)
            r_sc_1t, _ = run_rust(img_path, quality=75, scalar_dct=True, threads=1)
            r_simd_1t, _ = run_rust(img_path, quality=75, scalar_dct=False, threads=1)
            r_simd_ray, _ = run_rust(img_path, quality=75, scalar_dct=False, threads=None)
            ablation_rows.append({
                "image": img_path.name,
                "stratum": stratum,
                "c_o3_encode_only": c_ms,
                "rust_scalar_1t": r_sc_1t,
                "rust_simd_1t": r_simd_1t,
                "rust_simd_rayon": r_simd_ray,
            })

        # 4. Quality & PSNR sweep (q=25, 50, 75) on canonical bmp_source
        print("Running quality & PSNR sweep on canonical bmp_source images...")
        psnr_rows: list[dict] = []
        for img_name in CANONICAL_IMAGES:
            img_path = CANONICAL_DIR / img_name
            in_bytes = img_path.stat().st_size
            with Image.open(img_path) as orig_raw:
                orig_rgb = orig_raw.convert("RGB")
                for q in (25, 50, 75):
                    rust_ms, jpg_bytes = run_rust(img_path, quality=q)
                    with Image.open(TMP_RS_JPG) as dec_raw:
                        dec_rgb = dec_raw.convert("RGB")
                        psnr_db = compute_psnr_rgb(orig_rgb, dec_rgb)
                    psnr_rows.append({
                        "image": img_name,
                        "quality": q,
                        "width": orig_rgb.size[0],
                        "height": orig_rgb.size[1],
                        "input_bytes": in_bytes,
                        "jpg_bytes": jpg_bytes,
                        "compression_ratio": round(in_bytes / jpg_bytes, 4),
                        "size_pct": round((jpg_bytes / in_bytes) * 100.0, 2),
                        "psnr_db": round(psnr_db, 4),
                        "rust_ms": round(rust_ms, 4),
                    })

        # 5. Statistical Summary
        all_c = [r["c_ms"] for r in rows]
        all_r = [r["rust_ms"] for r in rows]
        all_sp = [r["speedup"] for r in rows]

        strata_summary = {}
        for st in ("small", "medium", "large"):
            sub = [r for r in rows if r["stratum"] == st]
            strata_summary[st] = {
                "c_ms": compute_stats([r["c_ms"] for r in sub]),
                "rust_ms": compute_stats([r["rust_ms"] for r in sub]),
                "speedup": compute_stats([r["speedup"] for r in sub]),
                "speedup_geometric_mean": geometric_mean([r["speedup"] for r in sub]),
            }

        abl_variants = ["c_o3_encode_only", "rust_scalar_1t", "rust_simd_1t", "rust_simd_rayon"]
        abl_overall_mean = {v: statistics.mean([r[v] for r in ablation_rows]) for v in abl_variants}
        abl_overall_median = {v: statistics.median([r[v] for r in ablation_rows]) for v in abl_variants}
        abl_by_stratum = {}
        for st in ("small", "medium", "large"):
            sub = [r for r in ablation_rows if r["stratum"] == st]
            abl_by_stratum[st] = {
                v: statistics.mean([r[v] for r in sub]) for v in abl_variants
            }

        summary = {
            "environment": {
                "os": platform.platform(),
                "machine": platform.machine(),
                "cpu_count": os.cpu_count(),
                "python_version": platform.python_version(),
                "dataset_seed": 42,
                "dataset_count": len(rows),
                "quality": 75,
            },
            "overall": {
                "c_ms": compute_stats(all_c),
                "rust_ms": compute_stats(all_r),
                "speedup": compute_stats(all_sp),
                "speedup_geometric_mean": geometric_mean(all_sp),
                "speedup_bootstrap_ci95": bootstrap_median_ci(all_sp, n_resamples=2000, seed=42),
            },
            "strata": strata_summary,
            "ablation_15": {
                "images": [r["image"] for r in ablation_rows],
                "overall_mean_ms": abl_overall_mean,
                "overall_median_ms": abl_overall_median,
                "by_stratum_mean_ms": abl_by_stratum,
                "rows": ablation_rows,
            },
            "psnr_sweep": psnr_rows,
        }

        summary_path = RESULTS_DIR / "summary.json"
        summary_path.write_text(json.dumps(summary, indent=2), encoding="utf-8")

        # 6. Generate SVG Charts
        render_latency_distribution_svg(summary, CHARTS_DIR / "latency_distribution.svg")
        render_speedup_and_ablation_svg(summary, CHARTS_DIR / "speedup_and_ablation.svg")
        render_rate_distortion_psnr_svg(psnr_rows, CHARTS_DIR / "rate_distortion_psnr.svg")

        print(f"Wrote {csv_path}")
        print(f"Wrote {summary_path}")
        print(f"Wrote SVG charts in {CHARTS_DIR}")
    finally:
        cleanup_tmp()


if __name__ == "__main__":
    main()
