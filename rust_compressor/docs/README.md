# Rust JPEG Compressor Documentation

This directory documents the design, architecture, and CLI specification of the Rust JPEG compressor (`rust_compressor`), a high-performance replacement and extension of the legacy C implementation in `../../legacy_c/`.

## Key Objectives

1. **Standard Baseline JFIF Output**: Emit standard-compliant Baseline JPEG (`.jpg`) files readable by any JPEG decoder, while preserving optional `--legacy-bin` compatibility (`JHFF` bitstream) for differential verification against the C reference.
2. **Data-Oriented SoA Pipeline**: Store 8x8 blocks in contiguous Structure-of-Arrays (`BlockPlane`) memory rather than pointer-chasing `double ***` allocations.
3. **Portable SIMD & Parallelism**: Accelerate 2D 8x8 DCT using `wide::f32x8` (with a scalar fallback via `--scalar-dct`) and parallelize block-level stages with `rayon`.
4. **Zero-Copy / Fast BMP Ingestion & Multi-Format Fallback**: Bulk-read 24-bit and 32-bit uncompressed BMP images directly into packed RGB buffers via `load_rgb_image`, with automatic fallback to `image::open` for non-standard BMPs and `.png`/`.jpg`/`.webp`/`.tiff` inputs.

## Contents

- [Architecture](architecture.md): Target SoA `BlockPlane` layout, SIMD DCT, Annex K Huffman coding, JFIF framing, and `rayon` concurrency model.
- [API and CLI Reference](api_and_cli.md): Planned command-line interface, flags, defaults, and exit behavior.
