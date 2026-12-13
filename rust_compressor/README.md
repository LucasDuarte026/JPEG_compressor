# Rust JPEG Compressor (`rust_compressor`)

Modern, idiomatic, zero-`unsafe` Rust baseline JFIF encoder (`jpeg-rust` CLI and `jpeg_compressor_rs` library crate).

## Quick Start

```bash
/home/luska/.cargo/bin/cargo build --manifest-path rust_compressor/Cargo.toml --release
/home/luska/.cargo/bin/cargo test --manifest-path rust_compressor/Cargo.toml
/home/luska/.cargo/bin/cargo bench --manifest-path rust_compressor/Cargo.toml
```

```bash
./rust_compressor/target/release/jpeg-rust -i assets/bmp_source/cano.bmp -o /tmp/cano.jpg -q 75
```

## Documentation

- [Architecture](docs/architecture.md): `BlockPlane` SoA layout, `wide::f32x8` SIMD 2D DCT, Annex K Huffman coding, JFIF framing, and `rayon` concurrency.
- [CLI & Library API Reference](docs/api_and_cli.md): CLI flags (`-q`, `-s`, `--legacy-bin`, `--threads`, `--scalar-dct`, `--no-fast-bmp`, `--quiet`) and `compress_to_jpeg` API.
- [Performance Analysis](docs/performance_analysis.md): Criterion microbenchmarks, 15-image ablation attribution, cache locality, zero-`unsafe` verification, and future optimization opportunities.
