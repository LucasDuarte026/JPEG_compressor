# CLI & Library API Reference

## Command-Line Interface

```text
jpeg-rust --input <PATH> --output <PATH> [OPTIONS]
```

### Required Arguments

| Flag | Description |
| :--- | :--- |
| `-i, --input <PATH>` | Path to the input image (`.bmp`, `.png`, `.jpg`, `.tiff`, `.webp`). |
| `-o, --output <PATH>` | Path to the output Baseline JFIF (`.jpg`) file. |

### Optional Flags

| Flag | Default | Description |
| :--- | :--- | :--- |
| `-q, --quality <1..=100>` | `75` | Compression quality level (`1..=100`) using IJG quantization table scaling. |
| `-s, --subsampling <420\|444>` | `420` | Chroma subsampling mode (`420` for 4:2:0, `444` for 4:4:4). |
| `--legacy-bin <PATH>` | `None` | Also write a legacy `JHFF` planar `.bin` bitstream to `<PATH>`. |
| `--threads <N>` | Auto | Number of `rayon` worker threads (`0` or omitted uses all logical cores; `N > 0` uses a local pool of `N` threads). |
| `--no-fast-bmp` | `false` | Disable the bulk-read fast BMP parser and decode via `image::open`. |
| `--scalar-dct` | `false` | Disable `wide::f32x8` SIMD DCT and use the scalar 2D FDCT implementation. |
| `--quiet` | `false` | Suppress the stdout compression summary. |

### Exit Codes

- `0`: Compression succeeded and output file(s) were written.
- Non-zero: Invalid CLI arguments, unsupported image format/dimensions, or I/O error.

## Library API (`jpeg_compressor_rs`)

```rust
pub fn compress_to_jpeg(
    input_path: &Path,
    output_path: &Path,
    config: &EncoderConfig,
    legacy_bin_path: Option<&Path>,
) -> Result<CompressionStats, CompressorError>
```

- `EncoderConfig`: configures `quality`, `subsampling` (`Subsampling::S420 | S444`), `dct_mode` (`DctMode::Simd | Scalar`), `fast_bmp`, and `threads`.
- `CompressionStats`: returns original `width`, `height`, `padded_width`, `padded_height`, `blocks_y`, `blocks_chr`, and `output_bytes`.
