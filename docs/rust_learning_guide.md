# Practical C-to-Rust Systems Guide

This guide maps five concrete systems-programming patterns in `legacy_c/` to their idiomatic, zero-`unsafe` counterparts in `rust_compressor/src/`.

## 1. Memory Layout: `double ***` vs `Vec<[f32; 64]>`

- **Legacy C (`legacy_c/src/image_utils.c`)**: Each `8x8` block is allocated as a `double **` array of 8 row pointers, inside a `double ***` array of `num_blocks` pointers. Freeing requires nested loops (`free_blocks_Y`, `free_blocks_chr`), and accessing `blocks[k][i][j]` incurs three dependent pointer dereferences.
- **Idiomatic Rust (`rust_compressor/src/color.rs`)**: `BlockPlane` stores `blocks: Vec<[f32; 64]>` with `blocks_w` and `blocks_h`.
  - **Single allocation**: `vec![[0.0f32; 64]; y_bw * y_bh]`.
  - **Automatic cleanup**: RAII (`Drop`) frees the buffer when `BlockPlane` leaves scope.
  - **Cache locality**: Each 64-element `f32` block occupies 256 contiguous bytes (4 cache lines on 64-byte x86_64 lines).

## 2. File I/O: Per-Byte `fread` vs Slice Bulk-Read

- **Legacy C (`legacy_c/src/image_utils.c`, `loadBMPImage`)**: Reads `b`, `g`, `r` one byte at a time inside `(i, j)` pixel loops via `fread(&b, 1, 1, input)`.
- **Idiomatic Rust (`rust_compressor/src/io.rs`, `load_rgb_image` & `try_parse_uncompressed_bmp`)**:
  - Reads the file into `Vec<u8>` with `std::fs::read(path)?`.
  - Validates BMP headers using checked arithmetic (`checked_mul`, `checked_add`) and fixed-width little-endian decoders (`u32::from_le_bytes`), returning `Option<RgbFrame>`.
  - Falls back to `image::open(path)` if the header is non-standard or the file is PNG/JPEG/WebP/TIFF.

## 3. Error Handling: `perror` + `exit(1)` vs `thiserror`

- **Legacy C**: Failures print to `stderr` via `perror` and terminate the process with `exit(1)` or `return -1`, making library reuse impossible.
- **Idiomatic Rust (`rust_compressor/src/lib.rs`, `CompressorError`)**:
  - Library functions return `Result<CompressionStats, CompressorError>` using `thiserror::Error` for typed variants (`Io`, `Image`, `InvalidDimensions`, `InvalidQuality`, `InvalidInput`).
  - Only the binary entry point (`rust_compressor/src/main.rs`) converts errors into user-facing CLI diagnostics and non-zero exit codes.

## 4. Vectorization: Scalar Triple Loops vs `wide::f32x8`

- **Legacy C**: Computes `B = M * A * M^T` with scalar `double` triple-nested loops.
- **Idiomatic Rust (`rust_compressor/src/dct.rs`, `dct_8x8_simd`)**:
  - Loads all 8 rows of the `8x8` block into `[f32x8; 8]` SIMD registers.
  - Performs an in-register `8x8` matrix transpose (`transpose_8x8`) using `wide::f32x8` blend/shuffle operations, avoiding `unsafe` target-specific intrinsics while compiling to AVX2/SSE/NEON instructions.
  - Preserves `dct_8x8_scalar` for `--scalar-dct` ablation and differential testing (`simd_matches_scalar_within_1e_3`).

## 5. Parallelism: Single-Threaded Loops vs Mutex-Free `rayon`

- **Rust (`rust_compressor/src/color.rs` & `rust_compressor/src/dct.rs`)**:
  - `y_blocks.par_chunks_mut(y_bw)` hands each worker thread an exclusive `&mut [[f32; 64]]` row slice during RGB-to-YCbCr conversion.
  - `transform_and_quantize_plane` allocates `q_blocks: Vec<[i16; 64]>` up front and zips `plane.blocks.par_iter()` with `q_blocks.par_iter_mut()`.
  - Because every thread owns disjoint indices, the borrow checker proves data-race freedom at compile time with zero mutexes.
