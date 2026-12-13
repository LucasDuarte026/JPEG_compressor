# Architecture & Baseline JPEG Theory

## 1. Baseline JPEG Compression Pipeline

Both `legacy_c` and `rust_compressor` implement the ITU-T T.81 / ISO 10918-1 baseline sequential JPEG pipeline:

1. **Color Space Conversion (`RGB -> YCbCr`)**: Separates luminance (`Y`) from chrominance (`Cb`, `Cr`) using ITU-R BT.601 coefficients and applies a `-128.0` level shift to center values around zero (`[-128.0, 127.0]`).
2. **Chroma Subsampling (`4:2:0` or `4:4:4`)**: In `4:2:0` mode, `Cb` and `Cr` are averaged over `2x2` pixel neighborhoods, reducing chrominance data by 75% while preserving perceived sharpness.
3. **8x8 Block Partitioning & Edge Padding**: Images are padded to `16x16` boundaries (`4:2:0`) or `8x8` boundaries (`4:4:4`) by replicating edge pixels.
4. **2D Forward Discrete Cosine Transform (FDCT)**: Each `8x8` block `A` is transformed into frequency space via `B = M * A * M^T`, concentrating signal energy in the top-left DC and low-frequency AC coefficients.
5. **Quantization & Zig-Zag Scan**: Coefficients are divided by perceptual quantization matrices (scaled by quality `q`) and rounded to nearest integers, then ordered along the 64-element zig-zag sequence to group trailing zeros together.
6. **Differential DC & Run-Length AC Huffman Coding**: DC coefficients are differentially encoded (`DC_i - DC_{i-1}`), and AC coefficients are encoded as `(run_of_zeros, size)` symbols using canonical Annex K Huffman tables.

## 2. Architectural Evolution: `legacy_c` vs `rust_compressor`

```mermaid
flowchart LR
    A["24/32-bit BMP Input"] --> B["legacy_c: Byte-wise fread"]
    A --> R["rust_compressor: Bulk std::fs::read + image::open fallback"]
    B --> C["double*** blocks + scalar loops"]
    R --> S["BlockPlane Vec<[f32; 64]> + rayon"]
    C --> D["Scalar 2D DCT + Quant + JHFF .bin"]
    S --> T["wide::f32x8 SIMD DCT + Quant + JFIF .jpg"]
```

### Why `rust_compressor` Is Faster and Safer

- **Contiguous SoA Block Memory (`BlockPlane`)**: `legacy_c` allocates `blocks[k][i][j]` as three levels of heap pointers (`double ***`), causing `1 + num_blocks * 9` heap allocations and pointer chasing. `rust_compressor` stores all blocks in a single `Vec<[f32; 64]>` (`256` bytes per block), keeping sequential blocks in L1/L2 cache.
- **Bulk I/O**: `legacy_c` issues three `fread(..., 1, 1, input)` syscalls per pixel. `rust_compressor` reads the entire file once into a `&[u8]` slice (`load_rgb_image`) and decodes rows directly.
- **Portable SIMD + Mutex-Free Parallelism**: `dct_8x8_simd` uses `wide::f32x8` register transposes on stable Rust, and `rayon::par_chunks_mut` / `par_iter_mut` processes disjoint block slices across all cores without locks.
- **Standard Container Output**: `rust_compressor` emits standard Baseline JFIF (`SOI`, `APP0`, `DQT`, `SOF0`, `DHT`, `SOS`, byte-stuffed entropy stream, `EOI`) readable by any image viewer or decoder.
