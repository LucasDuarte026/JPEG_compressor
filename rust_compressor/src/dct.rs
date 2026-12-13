use rayon::prelude::*;
use wide::f32x8;

use crate::color::BlockPlane;
use crate::quant::quantize_block;
use crate::DctMode;

/// Exact 8x8 Type-II DCT basis matrix `M[u][x] = alpha(u) * cos((2x + 1) * u * PI / 16)`.
const C0: f32 = 0.353_553_38; // 1 / sqrt(8)
const C1: f32 = 0.490_392_63; // 0.5 * cos(1 * pi / 16)
const C2: f32 = 0.461_939_78; // 0.5 * cos(2 * pi / 16)
const C3: f32 = 0.415_734_8; // 0.5 * cos(3 * pi / 16)
const C5: f32 = 0.277_785_12; // 0.5 * cos(5 * pi / 16)
const C6: f32 = 0.191_341_71; // 0.5 * cos(6 * pi / 16)
const C7: f32 = 0.097_545_16; // 0.5 * cos(7 * pi / 16)

#[rustfmt::skip]
const M_DCT: [[f32; 8]; 8] = [
    [C0,  C0,  C0,  C0,  C0,  C0,  C0,  C0],
    [C1,  C3,  C5,  C7, -C7, -C5, -C3, -C1],
    [C2,  C6, -C6, -C2, -C2, -C6,  C6,  C2],
    [C3, -C7, -C1, -C5,  C5,  C1,  C7, -C3],
    [C0, -C0, -C0,  C0,  C0, -C0, -C0,  C0],
    [C5, -C1,  C7,  C3, -C3, -C7,  C1, -C5],
    [C6, -C2,  C2, -C6, -C6,  C2, -C2,  C6],
    [C7, -C5,  C3, -C1,  C1, -C3,  C5, -C7],
];

/// Computes an in-place separable 2D 8x8 FDCT (`B = M * A * M^T`) using scalar arithmetic.
pub fn dct_8x8_scalar(block: &mut [f32; 64]) {
    let mut temp = [0.0f32; 64];

    // T = M * A
    for u in 0..8 {
        let m_row = &M_DCT[u];
        for j in 0..8 {
            let mut sum = 0.0f32;
            for x in 0..8 {
                sum += m_row[x] * block[x * 8 + j];
            }
            temp[u * 8 + j] = sum;
        }
    }

    // B = T * M^T
    for i in 0..8 {
        let t_row = &temp[i * 8..(i + 1) * 8];
        for v in 0..8 {
            let m_row = &M_DCT[v];
            let mut sum = 0.0f32;
            for k in 0..8 {
                sum += t_row[k] * m_row[k];
            }
            block[i * 8 + v] = sum;
        }
    }
}

/// Computes an in-place separable 2D 8x8 FDCT (`B = M * A * M^T`) using `wide::f32x8`
/// SIMD register transposes on stable Rust.
pub fn dct_8x8_simd(block: &mut [f32; 64]) {
    let rows: [f32x8; 8] = [
        f32x8::new([
            block[0], block[1], block[2], block[3], block[4], block[5], block[6], block[7],
        ]),
        f32x8::new([
            block[8], block[9], block[10], block[11], block[12], block[13], block[14], block[15],
        ]),
        f32x8::new([
            block[16], block[17], block[18], block[19], block[20], block[21], block[22], block[23],
        ]),
        f32x8::new([
            block[24], block[25], block[26], block[27], block[28], block[29], block[30], block[31],
        ]),
        f32x8::new([
            block[32], block[33], block[34], block[35], block[36], block[37], block[38], block[39],
        ]),
        f32x8::new([
            block[40], block[41], block[42], block[43], block[44], block[45], block[46], block[47],
        ]),
        f32x8::new([
            block[48], block[49], block[50], block[51], block[52], block[53], block[54], block[55],
        ]),
        f32x8::new([
            block[56], block[57], block[58], block[59], block[60], block[61], block[62], block[63],
        ]),
    ];

    // T = M * A
    let mut t = [f32x8::ZERO; 8];
    for u in 0..8 {
        let m_row = &M_DCT[u];
        let mut acc = f32x8::splat(m_row[0]) * rows[0];
        for x in 1..8 {
            acc += f32x8::splat(m_row[x]) * rows[x];
        }
        t[u] = acc;
    }

    // T^T
    let t_t = f32x8::transpose(t);

    // U = M * T^T = (M * A * M^T)^T = B^T
    let mut u_mat = [f32x8::ZERO; 8];
    for v in 0..8 {
        let m_row = &M_DCT[v];
        let mut acc = f32x8::splat(m_row[0]) * t_t[0];
        for k in 1..8 {
            acc += f32x8::splat(m_row[k]) * t_t[k];
        }
        u_mat[v] = acc;
    }

    // B = U^T = M * A * M^T
    let b = f32x8::transpose(u_mat);

    for (r, vec_row) in b.iter().enumerate() {
        let arr = vec_row.to_array();
        block[r * 8..(r + 1) * 8].copy_from_slice(&arr);
    }
}

/// Applies 2D 8x8 FDCT and quantization across all blocks of a `BlockPlane` in parallel.
pub fn transform_and_quantize_plane(
    plane: &BlockPlane,
    recip: &[f32; 64],
    mode: DctMode,
) -> Vec<[i32; 64]> {
    plane
        .blocks
        .par_iter()
        .map(|blk| {
            let mut work = *blk;
            match mode {
                DctMode::Simd => dct_8x8_simd(&mut work),
                DctMode::Scalar => dct_8x8_scalar(&mut work),
            }
            quantize_block(&work, recip)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_block_dc_and_ac_invariants() {
        let mut block = [10.0f32; 64];
        dct_8x8_simd(&mut block);
        assert!((block[0] - 80.0).abs() < 1e-4, "DC={}", block[0]);
        for (idx, &val) in block.iter().enumerate().skip(1) {
            assert!(val.abs() < 1e-4, "AC[{idx}]={val}");
        }
    }

    #[test]
    fn simd_matches_scalar_within_1e_3() {
        let mut max_diff = 0.0f32;
        for seed in 0..1000u32 {
            let mut a = [0.0f32; 64];
            for (i, v) in a.iter_mut().enumerate() {
                let x = seed.wrapping_mul(1_664_525).wrapping_add(i as u32 * 1013);
                *v = ((x % 256) as f32) - 128.0;
            }
            let mut b = a;
            dct_8x8_scalar(&mut a);
            dct_8x8_simd(&mut b);
            for i in 0..64 {
                max_diff = max_diff.max((a[i] - b[i]).abs());
            }
        }
        assert!(max_diff < 1e-3, "max_diff={max_diff}");
    }
}
