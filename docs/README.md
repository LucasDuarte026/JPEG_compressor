# Technical Documentation Index

This directory contains the architecture, C-to-Rust migration guide, and statistical benchmark documentation for `JPEG_compressor`.

## Contents

- [Architecture & JPEG Theory](architecture.md): End-to-end baseline JPEG pipeline and architectural evolution from `legacy_c` to `rust_compressor`.
- [C-to-Rust Learning Guide](rust_learning_guide.md): Practical systems-engineering guide comparing real C patterns in `legacy_c/` with idiomatic Rust in `rust_compressor/`.
- [100-Image Benchmark Report](benchmark_report.md): Paired statistical methodology, overall and per-stratum latency tables (`N = 100`), 15-image ablation attribution, and canonical PSNR rate-distortion results.

## Subproject Documentation

- [Legacy C Compressor (`legacy_c/README.md`)](../legacy_c/README.md): BMP header parsing, `double ***` block memory model, DCT/IDCT matrices, `JHFF` format, and `--encode-only` mode.
- [Rust Compressor (`rust_compressor/README.md`)](../rust_compressor/README.md): Hub for the Rust JFIF encoder, [Rust Architecture](../rust_compressor/docs/architecture.md), [CLI & Library API](../rust_compressor/docs/api_and_cli.md), and [Performance Analysis](../rust_compressor/docs/performance_analysis.md).

## Benchmark Visuals

- [Latency Distribution SVG](benchmarks/latency_distribution.svg)
- [Speedup & Ablation SVG](benchmarks/speedup_and_ablation.svg)
- [Rate-Distortion PSNR SVG](benchmarks/rate_distortion_psnr.svg)
