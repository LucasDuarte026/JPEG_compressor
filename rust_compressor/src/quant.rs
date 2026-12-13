use crate::CompressorError;

#[rustfmt::skip]
pub const LUMINANCE_Q50: [u8; 64] = [
    16, 11, 10, 16, 24,  40,  51,  61,
    12, 12, 14, 19, 26,  58,  60,  55,
    14, 13, 16, 24, 40,  57,  69,  56,
    14, 17, 22, 29, 51,  87,  80,  62,
    18, 22, 37, 56, 68,  109, 103, 77,
    24, 35, 55, 64, 81,  104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101,
    72, 92, 95, 98, 112, 100, 103, 99,
];

#[rustfmt::skip]
pub const CHROMINANCE_Q50: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99,
    18, 21, 26, 66, 99, 99, 99, 99,
    24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
];

#[derive(Debug, Clone)]
pub struct QuantTables {
    pub luma_u8: [u8; 64],
    pub chroma_u8: [u8; 64],
    pub luma_recip: [f32; 64],
    pub chroma_recip: [f32; 64],
}

impl QuantTables {
    /// Generates IJG-scaled luminance and chrominance quantization tables for `quality` in `1..=100`.
    pub fn from_quality(quality: u8) -> Result<Self, CompressorError> {
        if !(1..=100).contains(&quality) {
            return Err(CompressorError::InvalidQuality(quality));
        }

        let q = u32::from(quality);
        let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };

        let mut luma_u8 = [0u8; 64];
        let mut chroma_u8 = [0u8; 64];
        let mut luma_recip = [0.0f32; 64];
        let mut chroma_recip = [0.0f32; 64];

        for i in 0..64 {
            let l = ((u32::from(LUMINANCE_Q50[i]) * scale + 50) / 100).clamp(1, 255) as u8;
            let c = ((u32::from(CHROMINANCE_Q50[i]) * scale + 50) / 100).clamp(1, 255) as u8;
            luma_u8[i] = l;
            chroma_u8[i] = c;
            luma_recip[i] = 1.0 / f32::from(l);
            chroma_recip[i] = 1.0 / f32::from(c);
        }

        Ok(Self {
            luma_u8,
            chroma_u8,
            luma_recip,
            chroma_recip,
        })
    }
}

/// Quantizes an 8x8 DCT coefficient block using precomputed reciprocal quantization factors.
#[inline]
pub fn quantize_block(block: &[f32; 64], recip: &[f32; 64]) -> [i32; 64] {
    let mut out = [0i32; 64];
    for i in 0..64 {
        out[i] = (block[i] * recip[i]).round() as i32;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ijg_tables_match_legacy_c_at_q25_q50_q75() {
        let q50 = QuantTables::from_quality(50).expect("q50");
        assert_eq!(q50.luma_u8, LUMINANCE_Q50);
        assert_eq!(q50.chroma_u8, CHROMINANCE_Q50);

        let q25 = QuantTables::from_quality(25).expect("q25");
        assert_eq!(q25.luma_u8[0], 32);
        assert_eq!(q25.luma_u8[63], 198);
        assert_eq!(q25.chroma_u8[0], 34);
        assert_eq!(q25.chroma_u8[63], 198);

        let q75 = QuantTables::from_quality(75).expect("q75");
        assert_eq!(q75.luma_u8[0], 8);
        assert_eq!(q75.luma_u8[63], 50);
        assert_eq!(q75.chroma_u8[0], 9);
        assert_eq!(q75.chroma_u8[63], 50);

        assert!(QuantTables::from_quality(0).is_err());
        assert!(QuantTables::from_quality(101).is_err());
    }
}
