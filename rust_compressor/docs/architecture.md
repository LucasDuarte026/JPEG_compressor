# Rust JPEG Compressor Architecture

## Pipeline Overview

```mermaid
flowchart LR
    Input["Image Input (24/32-bit BMP, PNG, JPEG, WebP, TIFF)"] --> Ingest["load_rgb_image -> RgbFrame"]
    Ingest --> Planes["rgb_to_ycbcr_planes -> YCbCrPlanes (BlockPlane)"]
    Planes --> DCT["transform_and_quantize_plane (dct_8x8_simd / dct_8x8_scalar + quantize_block)"]
    DCT --> Huff["Annex K Huffman Encoding (src/huffman.rs)"]
    Huff --> JFIF["Baseline JFIF (.jpg) Writer (src/jfif.rs)"]
    DCT -. "--legacy-bin" .-> JHFF["Legacy JHFF (.bin) Writer (src/legacy_jhff.rs)"]
```

## Core Components (`jpeg_compressor_rs`)

### 1. Configuration & High-Level Pipeline (`src/lib.rs`)

- `EncoderConfig`: holds `quality: u8`, `subsampling: Subsampling` (`S420` | `S444`), `dct_mode: DctMode` (`Simd` | `Scalar`), `fast_bmp: bool`, and `threads: Option<usize>`.
- `CompressionStats`: records `width`, `height`, `padded_width`, `padded_height`, `blocks_y`, `blocks_chr`, and `output_bytes`.
- `CompressorError`: `thiserror`-derived error enum covering `Io`, `Image`, `InvalidDimensions`, `InvalidQuality`, and `InvalidInput`.
- `compress_to_jpeg(input_path, output_path, config, legacy_bin_path)`: orchestrates ingestion, color conversion, DCT + quantization, JFIF encoding, and optional `JHFF` output, using a local `rayon::ThreadPoolBuilder` when `config.threads` is `Some(n)` with `n > 0`.

### 2. Image Ingestion (`src/io.rs`)

- `RgbFrame`: tightly packed top-down RGB buffer (`width * height * 3` bytes).
- `load_rgb_image(path, fast_bmp)`: when `fast_bmp` is `true` and the extension is `.bmp` (case-insensitive), performs a bulk-read zero-seek parse of uncompressed 24-bit and 32-bit `BITMAPINFOHEADER` BMPs (supporting both bottom-up and top-down `biHeight` with 4-byte row stride alignment and BGR(A)-to-RGB conversion). Non-standard BMPs (compressed, OS/2, paletted) and all other formats (`.png`, `.jpg`, `.webp`, `.tiff`) fall back cleanly to `image::open(path)?.to_rgb8()`.

### 3. Memory Layout & Color Conversion (`src/color.rs`)

- `BlockPlane`: stores 8x8 blocks in a contiguous `Vec<[f32; 64]>` with `blocks_w` and `blocks_h`, eliminating per-block heap allocations (`double ***`).
- `YCbCrPlanes`: groups `y`, `cb`, `cr` `BlockPlane`s alongside `padded_width` and `padded_height`.
- `rgb_to_ycbcr_planes(frame, subsampling)`: replicate edge-pads arbitrary positive dimensions to `16x16` (`S420`) or `8x8` (`S444`), applies BT.601 RGB-to-YCbCr conversion with `-128.0` level shift using `rayon` row/block parallelism, and performs 2x2 box averaging for `S420` chroma planes.

### 4. Quantization (`src/quant.rs`)

- `LUMINANCE_Q50` and `CHROMINANCE_Q50`: baseline JPEG quantization tables matching `legacy_c`.
- `QuantTables::from_quality(quality)`: validates `1..=100` and applies IJG scaling (`((base * scale + 50) / 100).clamp(1, 255)`), precomputing `luma_recip` and `chroma_recip` (`1.0 / q`) for fast multiplication.
- `quantize_block(block, recip)`: produces `[i32; 64]` quantized coefficients via `(val * r).round() as i32`.

### 5. 2D 8x8 FDCT (`src/dct.rs`)

- `dct_8x8_simd(block)`: computes `B = M * A * M^T` using `[wide::f32x8; 8]` and `f32x8::transpose` on stable Rust with zero `unsafe`.
- `dct_8x8_scalar(block)`: pure scalar reference implementation of `B = M * A * M^T`.
- `transform_and_quantize_plane(plane, recip, mode)`: executes DCT + quantization across all blocks in `BlockPlane` in parallel via `rayon::par_iter`.

### 6. Annex K Huffman Coding (`src/huffman.rs`)

- `ZIGZAG_ORDER`: row-major 8x8 zig-zag scan indices matching `g_zigzag_map`.
- Canonical Annex K tables (`STD_LUMA_DC_*`, `STD_CHROMA_DC_*`, `STD_LUMA_AC_*`, `STD_CHROMA_AC_*`) compiled into `HuffmanTables::standard()`.
- `BitWriter`: 64-bit accumulator emitting MSB-first bytes with automatic `0xFF -> 0xFF 0x00` byte stuffing and `1`-bit padding on `flush()`.
- `encode_block_coeffs`: encodes differential DC (clamped to category `<= 11`) and zig-zag AC runs with `ZRL` (`0xF0`) and `EOB` (`0x00`) (clamped to category `<= 10`).

### 7. Baseline JFIF & Legacy `JHFF` Writers (`src/jfif.rs`, `src/legacy_jhff.rs`, `src/cli.rs`, `src/main.rs`)

- `encode_jfif`: writes `SOI` (`FF D8`), `APP0` (`FF E0` JFIF 1.01), `DQT` (`FF DB` tables `0` and `1` in `ZIGZAG_ORDER`), `SOF0` (`FF C0` recording original unpadded `height` and `width`), `DHT` (`FF C4` for all 4 Annex K tables), `SOS` (`FF DA`), interleaved MCU scan (`S420`: `Y00, Y01, Y10, Y11, Cb, Cr`; `S444`: `Y, Cb, Cr`), and `EOI` (`FF D9`).
- `encode_legacy_jhff`: writes the 32-byte little-endian `JHFF` header followed by independently flushed planar `Y`, `Cb`, and `Cr` Huffman bitstreams.
- `src/cli.rs` and `src/main.rs`: `clap` derive CLI (`jpeg-rust`) with `anyhow::Result<()>` error reporting.
