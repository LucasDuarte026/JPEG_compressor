#[rustfmt::skip]
pub const ZIGZAG_ORDER: [usize; 64] = [
     0,  1,  8, 16,  9,  2,  3, 10,
    17, 24, 32, 25, 18, 11,  4,  5,
    12, 19, 26, 33, 40, 48, 41, 34,
    27, 20, 13,  6,  7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36,
    29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46,
    53, 60, 61, 54, 47, 55, 62, 63,
];

pub const STD_LUMA_DC_BITS: [u8; 16] = [
    0x00, 0x01, 0x05, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const STD_LUMA_DC_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

pub const STD_CHROMA_DC_BITS: [u8; 16] = [
    0x00, 0x03, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];
pub const STD_CHROMA_DC_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

pub const STD_LUMA_AC_BITS: [u8; 16] = [
    0x00, 0x02, 0x01, 0x03, 0x03, 0x02, 0x04, 0x03, 0x05, 0x05, 0x04, 0x04, 0x00, 0x00, 0x01, 0x7D,
];
#[rustfmt::skip]
pub const STD_LUMA_AC_VALS: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
    0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xA1, 0x08, 0x23, 0x42, 0xB1, 0xC1, 0x15, 0x52, 0xD1, 0xF0,
    0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0A, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x25, 0x26, 0x27, 0x28,
    0x29, 0x2A, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
    0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
    0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7,
    0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3, 0xC4, 0xC5,
    0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA, 0xE1, 0xE2,
    0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
    0xF9, 0xFA,
];

pub const STD_CHROMA_AC_BITS: [u8; 16] = [
    0x00, 0x02, 0x01, 0x02, 0x04, 0x04, 0x03, 0x04, 0x07, 0x05, 0x04, 0x04, 0x00, 0x01, 0x02, 0x77,
];
#[rustfmt::skip]
pub const STD_CHROMA_AC_VALS: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
    0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xA1, 0xB1, 0xC1, 0x09, 0x23, 0x33, 0x52, 0xF0,
    0x15, 0x62, 0x72, 0xD1, 0x0A, 0x16, 0x24, 0x34, 0xE1, 0x25, 0xF1, 0x17, 0x18, 0x19, 0x1A, 0x26,
    0x27, 0x28, 0x29, 0x2A, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
    0x49, 0x4A, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5A, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
    0x69, 0x6A, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7A, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
    0x88, 0x89, 0x8A, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0xA2, 0xA3, 0xA4, 0xA5,
    0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xC2, 0xC3,
    0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xCA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8, 0xD9, 0xDA,
    0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9, 0xEA, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8,
    0xF9, 0xFA,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HuffmanCode {
    pub code: u16,
    pub length: u8,
}

#[derive(Debug, Clone)]
pub struct HuffmanTables {
    pub dc_luma: [HuffmanCode; 12],
    pub dc_chroma: [HuffmanCode; 12],
    pub ac_luma: [HuffmanCode; 256],
    pub ac_chroma: [HuffmanCode; 256],
}

fn build_canonical_table<const N: usize>(bits: &[u8; 16], vals: &[u8]) -> [HuffmanCode; N] {
    let mut table = [HuffmanCode::default(); N];
    let mut code: u32 = 0;
    let mut k = 0usize;

    for (i, &count) in bits.iter().enumerate() {
        let length = (i + 1) as u8;
        for _ in 0..count {
            if k >= vals.len() {
                return table;
            }
            let sym = usize::from(vals[k]);
            k += 1;
            if sym < N {
                table[sym] = HuffmanCode {
                    code: code as u16,
                    length,
                };
            }
            code += 1;
        }
        code <<= 1;
    }

    table
}

impl HuffmanTables {
    /// Builds the four canonical JPEG Annex K Huffman lookup tables.
    pub fn standard() -> Self {
        Self {
            dc_luma: build_canonical_table(&STD_LUMA_DC_BITS, &STD_LUMA_DC_VALS),
            dc_chroma: build_canonical_table(&STD_CHROMA_DC_BITS, &STD_CHROMA_DC_VALS),
            ac_luma: build_canonical_table(&STD_LUMA_AC_BITS, &STD_LUMA_AC_VALS),
            ac_chroma: build_canonical_table(&STD_CHROMA_AC_BITS, &STD_CHROMA_AC_VALS),
        }
    }
}

/// MSB-first JPEG bitstream writer with automatic `0xFF -> 0xFF 0x00` byte stuffing.
#[derive(Debug, Clone)]
pub struct BitWriter {
    buf: Vec<u8>,
    acc: u64,
    bit_count: u32,
}

impl BitWriter {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
            acc: 0,
            bit_count: 0,
        }
    }

    #[inline]
    fn push_stuffed_byte(&mut self, byte: u8) {
        self.buf.push(byte);
        if byte == 0xFF {
            self.buf.push(0x00);
        }
    }

    /// Appends `length` least-significant bits of `code` in MSB-first order.
    #[inline]
    pub fn write_bits(&mut self, code: u32, length: u8) {
        if length == 0 {
            return;
        }
        let len = u32::from(length).min(32);
        let mask = !0u32 >> (32 - len);
        let masked = u64::from(code & mask);
        self.acc = (self.acc << len) | masked;
        self.bit_count += len;

        while self.bit_count >= 8 {
            self.bit_count -= 8;
            let byte = ((self.acc >> self.bit_count) & 0xFF) as u8;
            self.push_stuffed_byte(byte);
        }
    }

    /// Pads any remaining partial byte with `1` bits and applies `0xFF -> 0xFF 0x00` stuffing.
    pub fn flush(&mut self) {
        if self.bit_count > 0 {
            let pad_bits = 8 - self.bit_count;
            let byte = (((self.acc << pad_bits) & 0xFF) | ((1u64 << pad_bits) - 1)) as u8;
            self.push_stuffed_byte(byte);
            self.acc = 0;
            self.bit_count = 0;
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

#[inline]
fn category_and_amplitude(value: i32) -> (u8, u32) {
    if value == 0 {
        return (0, 0);
    }
    let abs_val = value.unsigned_abs();
    let category = (u32::BITS - abs_val.leading_zeros()) as u8;
    let amplitude = if value > 0 {
        abs_val
    } else {
        ((1u32 << category) - 1) - abs_val
    };
    (category, amplitude)
}

/// Zig-zag scans and Huffman-encodes one quantized 8x8 coefficient block.
pub fn encode_block_coeffs(
    block: &[i32; 64],
    prev_dc: &mut i32,
    dc_table: &[HuffmanCode; 12],
    ac_table: &[HuffmanCode; 256],
    writer: &mut BitWriter,
) {
    let dc_val = block[ZIGZAG_ORDER[0]];
    let dc_diff = (dc_val - *prev_dc).clamp(-2047, 2047);
    *prev_dc = dc_val;

    let (dc_cat, dc_amp) = category_and_amplitude(dc_diff);
    let dc_huff = dc_table[usize::from(dc_cat)];
    writer.write_bits(u32::from(dc_huff.code), dc_huff.length);
    if dc_cat > 0 {
        writer.write_bits(dc_amp, dc_cat);
    }

    let mut zero_run = 0u8;
    for &zz_idx in &ZIGZAG_ORDER[1..] {
        let ac_val = block[zz_idx].clamp(-1023, 1023);
        if ac_val == 0 {
            zero_run += 1;
        } else {
            while zero_run >= 16 {
                let zrl = ac_table[0xF0];
                writer.write_bits(u32::from(zrl.code), zrl.length);
                zero_run -= 16;
            }
            let (ac_cat, ac_amp) = category_and_amplitude(ac_val);
            let sym = (usize::from(zero_run) << 4) | usize::from(ac_cat);
            let ac_huff = ac_table[sym];
            writer.write_bits(u32::from(ac_huff.code), ac_huff.length);
            writer.write_bits(ac_amp, ac_cat);
            zero_run = 0;
        }
    }

    if zero_run > 0 {
        let eob = ac_table[0x00];
        writer.write_bits(u32::from(eob.code), eob.length);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annex_k_bits_sums_match_vals_lengths() {
        let sum = |bits: &[u8; 16]| bits.iter().map(|&b| usize::from(b)).sum::<usize>();
        assert_eq!(sum(&STD_LUMA_DC_BITS), STD_LUMA_DC_VALS.len());
        assert_eq!(sum(&STD_CHROMA_DC_BITS), STD_CHROMA_DC_VALS.len());
        assert_eq!(sum(&STD_LUMA_AC_BITS), STD_LUMA_AC_VALS.len());
        assert_eq!(sum(&STD_CHROMA_AC_BITS), STD_CHROMA_AC_VALS.len());
    }

    #[test]
    fn canonical_tables_match_annex_k_dc_luma() {
        let tables = HuffmanTables::standard();
        assert_eq!(
            tables.dc_luma[0],
            HuffmanCode {
                code: 0x00,
                length: 2
            }
        );
        assert_eq!(
            tables.dc_luma[1],
            HuffmanCode {
                code: 0x02,
                length: 3
            }
        );
        assert_eq!(
            tables.dc_luma[11],
            HuffmanCode {
                code: 0x1FE,
                length: 9
            }
        );
        assert_eq!(tables.ac_luma[0x00].length, 4); // EOB
        assert_eq!(tables.ac_luma[0xF0].length, 11); // ZRL
    }

    #[test]
    fn bitwriter_pads_ones_and_stuffs_0xff() {
        let mut writer = BitWriter::with_capacity(8);
        writer.write_bits(0b1111_1111, 8);
        writer.write_bits(0b1_1111, 5);
        writer.flush();
        assert_eq!(writer.into_bytes(), vec![0xFF, 0x00, 0xFF, 0x00]);
    }

    #[test]
    fn category_and_amplitude_handles_pos_neg_zero() {
        assert_eq!(category_and_amplitude(0), (0, 0));
        assert_eq!(category_and_amplitude(1), (1, 1));
        assert_eq!(category_and_amplitude(-1), (1, 0));
        assert_eq!(category_and_amplitude(-5), (3, 2));
        assert_eq!(category_and_amplitude(27), (5, 27));
    }
}
