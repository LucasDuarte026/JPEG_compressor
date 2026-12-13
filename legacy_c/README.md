# Legacy C JPEG Compressor (`legacy_c`)

Educational C99 implementation of a baseline JPEG encoder and decoder written from scratch without external image libraries (USP-ICMC SCC0661).

## Build & Usage

```bash
make -C legacy_c all     # Builds ./legacy_c/bin/main (-Wall -O2)
make -C legacy_c bench   # Builds ./legacy_c/bin/main_bench (-O3 -march=native -DNDEBUG)
```

### CLI

```bash
./legacy_c/bin/main <quality: 25|50|75> <source.bmp> <result.bmp> [--encode-only]
```

- `<quality>`: Must be `25`, `50`, or `75`.
- `<source.bmp>`: Uncompressed 24-bit or 32-bit `BITMAPINFOHEADER` BMP.
- `<result.bmp>`: Path for the reconstructed BMP (the encoder also writes `<result>.bin` by replacing `.bmp` with `.bin`).
- `--encode-only`: Exits immediately after writing the `.bin` bitstream and freeing blocks, skipping Huffman decoding and IDCT reconstruction (used by the paired benchmark).

## Internal Architecture

1. **BMP Ingestion (`legacy_c/src/image_utils.c`, `legacy_c/include/image_utils.h`)**:
   - Reads `BITMAPFILEHEADER` and `BITMAPINFOHEADER` field-by-field (`leituraHeader`, `leituraInfoHeader`).
   - Reads BGR/BGRA pixels byte-by-byte via `fread` in `loadBMPImage`, handling bottom-up row order and 4-byte row padding.
2. **Block Memory Model (`double ***`)**:
   - Allocates `blocks_y` and `blocks_chr` as `double ***` (array of `num_blocks` pointers to `8` row pointers of `8` `double`s).
   - Freed via `free_blocks_Y` and `free_blocks_chr`.
3. **2D DCT / IDCT & Quantization (`Q25`, `Q50`, `Q75`)**:
   - Computes `B = M * A * M^T` and `A = M^T * B * M` using embedded `8x8` transform matrices and triple-nested `double` loops.
   - Quantizes coefficients against fixed luminance and chrominance tables for `25%`, `50%`, and `75%` quality.
4. **Custom `JHFF` Bitstream Format (`HuffmanFileHeader`)**:
   - Writes a 32-byte header (`magic = "JHFF"`, `width`, `height`, `num_blocks_y`, `num_blocks_chr`, `len_y`, `len_cb`, `len_cr`) followed by three byte-padded canonical Annex K Huffman bitstreams (`Y`, `Cb`, `Cr`) via `BitstreamWriter`.
   - When `--encode-only` is omitted, `BitstreamReader` decodes all three planes back to a reconstructed BMP.
