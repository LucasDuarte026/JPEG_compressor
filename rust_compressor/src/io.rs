use std::path::Path;

use crate::CompressorError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// Loads an image from disk into a tightly packed top-down RGB buffer (`width * height * 3`).
///
/// When `fast_bmp` is `true` and the file extension is `.bmp` (case-insensitive),
/// attempts a bulk-read zero-seek parse of uncompressed 24-bit or 32-bit `BITMAPINFOHEADER`
/// BMPs, falling back cleanly to `image::open` for non-standard headers or other formats.
pub fn load_rgb_image(path: &Path, fast_bmp: bool) -> Result<RgbFrame, CompressorError> {
    let is_bmp = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("bmp"));

    if fast_bmp && is_bmp {
        let bytes = std::fs::read(path)?;
        if let Some(frame) = try_parse_uncompressed_bmp(&bytes) {
            return Ok(frame);
        }
    }

    let img = image::open(path)?.to_rgb8();
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return Err(CompressorError::InvalidDimensions { width, height });
    }
    Ok(RgbFrame {
        width,
        height,
        data: img.into_raw(),
    })
}

fn try_parse_uncompressed_bmp(bytes: &[u8]) -> Option<RgbFrame> {
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return None;
    }

    let bf_off_bits = u32::from_le_bytes(bytes[10..14].try_into().ok()?) as usize;
    let bi_size = u32::from_le_bytes(bytes[14..18].try_into().ok()?) as usize;
    if bi_size < 40 {
        return None;
    }

    let bi_width = i32::from_le_bytes(bytes[18..22].try_into().ok()?);
    let bi_height = i32::from_le_bytes(bytes[22..26].try_into().ok()?);
    if bi_width <= 0 || bi_height == 0 {
        return None;
    }

    let bi_planes = u16::from_le_bytes(bytes[26..28].try_into().ok()?);
    let bi_bit_count = u16::from_le_bytes(bytes[28..30].try_into().ok()?);
    let bi_compression = u32::from_le_bytes(bytes[30..34].try_into().ok()?);

    if bi_planes != 1 || bi_compression != 0 || (bi_bit_count != 24 && bi_bit_count != 32) {
        return None;
    }

    let width = bi_width as u32;
    let height = bi_height.unsigned_abs();
    let top_down = bi_height < 0;

    let w_usize = usize::try_from(width).ok()?;
    let h_usize = usize::try_from(height).ok()?;
    let bpp = usize::from(bi_bit_count);
    let row_stride = bpp.checked_mul(w_usize)?.checked_add(31)? / 32 * 4;
    let pixel_bytes_len = row_stride.checked_mul(h_usize)?;
    let min_header_end = 14usize.checked_add(bi_size)?;
    let end_offset = bf_off_bits.checked_add(pixel_bytes_len)?;
    if bf_off_bits < min_header_end || end_offset > bytes.len() {
        return None;
    }

    let out_len = w_usize.checked_mul(h_usize)?.checked_mul(3)?;
    let mut data = vec![0u8; out_len];
    let src_pixels = &bytes[bf_off_bits..end_offset];
    let bytes_per_pixel = bpp / 8;
    let src_row_active = w_usize * bytes_per_pixel;
    let dst_row_bytes = w_usize * 3;

    for y in 0..h_usize {
        let src_y = if top_down { y } else { h_usize - 1 - y };
        let src_start = src_y * row_stride;
        let src_row = &src_pixels[src_start..src_start + src_row_active];
        let dst_row = &mut data[y * dst_row_bytes..(y + 1) * dst_row_bytes];

        for (dst, src) in dst_row
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(src_row.chunks_exact(bytes_per_pixel))
        {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
        }
    }

    Some(RgbFrame {
        width,
        height,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn build_bmp(width: u32, height: i32, bit_count: u16, rgb: &[u8]) -> Vec<u8> {
        let abs_h = height.unsigned_abs() as usize;
        let w = width as usize;
        let bpp = usize::from(bit_count);
        let row_stride = (bpp * w).div_ceil(32) * 4;
        let pixel_size = row_stride * abs_h;
        let file_size = 54 + pixel_size;

        let mut buf = Vec::with_capacity(file_size);
        buf.extend_from_slice(b"BM");
        buf.extend_from_slice(&(file_size as u32).to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&54u32.to_le_bytes());

        buf.extend_from_slice(&40u32.to_le_bytes());
        buf.extend_from_slice(&(width as i32).to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&bit_count.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&(pixel_size as u32).to_le_bytes());
        buf.extend_from_slice(&2835i32.to_le_bytes());
        buf.extend_from_slice(&2835i32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        let top_down = height < 0;
        let mut pixels = vec![0u8; pixel_size];
        let step = bpp / 8;
        for y in 0..abs_h {
            let src_y = if top_down { y } else { abs_h - 1 - y };
            for x in 0..w {
                let rgb_idx = (y * w + x) * 3;
                let dst_idx = src_y * row_stride + x * step;
                pixels[dst_idx] = rgb[rgb_idx + 2];
                pixels[dst_idx + 1] = rgb[rgb_idx + 1];
                pixels[dst_idx + 2] = rgb[rgb_idx];
                if step == 4 {
                    pixels[dst_idx + 3] = 255;
                }
            }
        }
        buf.extend_from_slice(&pixels);
        buf
    }

    #[test]
    fn fast_bmp_matches_image_open_24_and_32_bit() {
        let rgb = vec![
            10, 20, 30, 40, 50, 60, 70, 80, 90, // row 0 (3x2, non-multiple-of-4 stride)
            100, 110, 120, 130, 140, 150, 160, 170, 180, // row 1
        ];
        for (height, bpp) in [(2, 24), (-2, 24), (2, 32), (-2, 32)] {
            let bmp_bytes = build_bmp(3, height, bpp, &rgb);
            let mut tmp = NamedTempFile::with_suffix(".bmp").expect("temp file");
            tmp.write_all(&bmp_bytes).expect("write bmp");

            let fast = load_rgb_image(tmp.path(), true).expect("fast bmp");
            let slow = load_rgb_image(tmp.path(), false).expect("image::open bmp");
            assert_eq!(fast, slow);
            assert_eq!(fast.data, rgb);
        }
    }
}
