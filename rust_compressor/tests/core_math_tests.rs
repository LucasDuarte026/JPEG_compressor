use std::path::Path;

use jpeg_compressor_rs::color::rgb_to_ycbcr_planes;
use jpeg_compressor_rs::dct::{dct_8x8_scalar, dct_8x8_simd};
use jpeg_compressor_rs::io::{load_rgb_image, RgbFrame};
use jpeg_compressor_rs::quant::QuantTables;
use jpeg_compressor_rs::{CompressorError, Subsampling};

#[rustfmt::skip]
const LEGACY_LUMINANCE_Q75: [u8; 64] = [
    8, 6, 5, 8, 12, 20, 26, 31,
    6, 6, 7, 10, 13, 29, 30, 28,
    7, 7, 8, 12, 20, 29, 35, 28,
    7, 9, 11, 15, 26, 44, 40, 31,
    9, 11, 19, 28, 34, 55, 52, 39,
    12, 18, 28, 32, 41, 52, 57, 46,
    25, 32, 39, 44, 52, 61, 60, 51,
    36, 46, 48, 49, 56, 50, 52, 50,
];

#[rustfmt::skip]
const LEGACY_CHROMINANCE_Q75: [u8; 64] = [
    9, 9, 12, 24, 50, 50, 50, 50,
    9, 11, 13, 33, 50, 50, 50, 50,
    12, 13, 28, 50, 50, 50, 50, 50,
    24, 33, 50, 50, 50, 50, 50, 50,
    50, 50, 50, 50, 50, 50, 50, 50,
    50, 50, 50, 50, 50, 50, 50, 50,
    50, 50, 50, 50, 50, 50, 50, 50,
    50, 50, 50, 50, 50, 50, 50, 50,
];

#[rustfmt::skip]
const LEGACY_LUMINANCE_Q50: [u8; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61,
    12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77,
    24, 35, 55, 64, 81, 104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101,
    72, 92, 95, 98, 112, 100, 103, 99,
];

#[rustfmt::skip]
const LEGACY_CHROMINANCE_Q50: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99,
    18, 21, 26, 66, 99, 99, 99, 99,
    24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
];

#[rustfmt::skip]
const LEGACY_LUMINANCE_Q25: [u8; 64] = [
    32, 22, 20, 32, 48, 80, 102, 122,
    24, 24, 28, 38, 52, 116, 120, 110,
    28, 26, 32, 48, 80, 114, 138, 112,
    28, 34, 44, 58, 102, 174, 160, 124,
    36, 44, 74, 112, 136, 218, 206, 154,
    48, 70, 110, 128, 162, 208, 226, 184,
    98, 128, 156, 174, 206, 242, 240, 202,
    144, 184, 190, 196, 224, 200, 206, 198,
];

#[rustfmt::skip]
const LEGACY_CHROMINANCE_Q25: [u8; 64] = [
    34, 36, 48, 94, 198, 198, 198, 198,
    36, 42, 52, 132, 198, 198, 198, 198,
    48, 52, 112, 198, 198, 198, 198, 198,
    94, 132, 198, 198, 198, 198, 198, 198,
    198, 198, 198, 198, 198, 198, 198, 198,
    198, 198, 198, 198, 198, 198, 198, 198,
    198, 198, 198, 198, 198, 198, 198, 198,
    198, 198, 198, 198, 198, 198, 198, 198,
];

#[test]
fn req01_fast_bmp_matches_image_open_on_cano_and_colors() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["cano.bmp", "colors.bmp"] {
        let path = manifest_dir.join("../assets/bmp_source").join(name);
        let fast = load_rgb_image(&path, true).expect("fast_bmp=true load");
        let slow = load_rgb_image(&path, false).expect("fast_bmp=false load");
        assert_eq!(fast.width, slow.width, "{name} width mismatch");
        assert_eq!(fast.height, slow.height, "{name} height mismatch");
        assert_eq!(fast.data, slow.data, "{name} pixel buffer mismatch");
        assert_eq!(
            fast.data.len(),
            (fast.width as usize) * (fast.height as usize) * 3,
            "{name} expected packed RGB length"
        );
    }
}

#[test]
fn req02_edge_padding_17x23_and_1x1() {
    // 1x1 synthetic frame with non-neutral RGB=(200, 100, 50)
    let frame_1x1 = RgbFrame {
        width: 1,
        height: 1,
        data: vec![200, 100, 50],
    };
    let exp_y = 0.299 * 200.0 + 0.587 * 100.0 + 0.114 * 50.0 - 128.0;
    let exp_cb = -0.168_736 * 200.0 - 0.331_264 * 100.0 + 0.5 * 50.0;
    let exp_cr = 0.5 * 200.0 - 0.418_688 * 100.0 - 0.081_312 * 50.0;

    let p420_1x1 = rgb_to_ycbcr_planes(&frame_1x1, Subsampling::S420);
    assert_eq!(p420_1x1.padded_width, 16);
    assert_eq!(p420_1x1.padded_height, 16);
    assert_eq!(p420_1x1.y.blocks_w, 2);
    assert_eq!(p420_1x1.y.blocks_h, 2);
    assert_eq!(p420_1x1.cb.blocks_w, 1);
    assert_eq!(p420_1x1.cb.blocks_h, 1);
    for blk in &p420_1x1.y.blocks {
        for &v in blk {
            assert!((v - exp_y).abs() < 1e-4, "1x1 S420 Y={v} vs {exp_y}");
        }
    }
    for &v in &p420_1x1.cb.blocks[0] {
        assert!((v - exp_cb).abs() < 1e-4, "1x1 S420 Cb={v} vs {exp_cb}");
    }
    for &v in &p420_1x1.cr.blocks[0] {
        assert!((v - exp_cr).abs() < 1e-4, "1x1 S420 Cr={v} vs {exp_cr}");
    }

    let p444_1x1 = rgb_to_ycbcr_planes(&frame_1x1, Subsampling::S444);
    assert_eq!(p444_1x1.padded_width, 8);
    assert_eq!(p444_1x1.padded_height, 8);
    assert_eq!(p444_1x1.y.blocks_w, 1);
    assert_eq!(p444_1x1.y.blocks_h, 1);
    assert_eq!(p444_1x1.cb.blocks_w, 1);
    assert_eq!(p444_1x1.cb.blocks_h, 1);
    for &v in &p444_1x1.y.blocks[0] {
        assert!((v - exp_y).abs() < 1e-4, "1x1 S444 Y={v} vs {exp_y}");
    }
    for &v in &p444_1x1.cb.blocks[0] {
        assert!((v - exp_cb).abs() < 1e-4, "1x1 S444 Cb={v} vs {exp_cb}");
    }
    for &v in &p444_1x1.cr.blocks[0] {
        assert!((v - exp_cr).abs() < 1e-4, "1x1 S444 Cr={v} vs {exp_cr}");
    }

    // 17x23 synthetic frame where border pixels have distinct values
    let w = 17usize;
    let h = 23usize;
    let mut data = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            data[idx] = (x * 13 % 256) as u8;
            data[idx + 1] = (y * 11 % 256) as u8;
            data[idx + 2] = ((x + y) * 7 % 256) as u8;
        }
    }
    let frame_17x23 = RgbFrame {
        width: 17,
        height: 23,
        data,
    };

    let p420 = rgb_to_ycbcr_planes(&frame_17x23, Subsampling::S420);
    assert_eq!(p420.padded_width, 32);
    assert_eq!(p420.padded_height, 32);
    assert_eq!(p420.y.blocks_w, 4);
    assert_eq!(p420.y.blocks_h, 4);
    assert_eq!(p420.cb.blocks_w, 2);
    assert_eq!(p420.cb.blocks_h, 2);

    // Check replicate edge-padding in Y at (x=31, y=31) -> replicates (16, 22)
    let corner_idx = ((22 * w) + 16) * 3;
    let cr = f32::from(frame_17x23.data[corner_idx]);
    let cg = f32::from(frame_17x23.data[corner_idx + 1]);
    let cb = f32::from(frame_17x23.data[corner_idx + 2]);
    let corner_y = 0.299 * cr + 0.587 * cg + 0.114 * cb - 128.0;
    let last_y_blk = &p420.y.blocks[4 * 4 - 1];
    assert!(
        (last_y_blk[63] - corner_y).abs() < 1e-4,
        "17x23 S420 corner replicate Y={} vs {corner_y}",
        last_y_blk[63]
    );
    // Check right-edge replication at (x=20, y=5) -> block (bx=2, by=0), local (dx=4, dy=5)
    let edge_r_idx = (5 * w + 16) * 3;
    let edge_r_y = 0.299 * f32::from(frame_17x23.data[edge_r_idx])
        + 0.587 * f32::from(frame_17x23.data[edge_r_idx + 1])
        + 0.114 * f32::from(frame_17x23.data[edge_r_idx + 2])
        - 128.0;
    let got_r_y = p420.y.blocks[2][5 * 8 + 4];
    assert!(
        (got_r_y - edge_r_y).abs() < 1e-4,
        "17x23 S420 right-edge Y={got_r_y} vs {edge_r_y}"
    );

    let p444 = rgb_to_ycbcr_planes(&frame_17x23, Subsampling::S444);
    assert_eq!(p444.padded_width, 24);
    assert_eq!(p444.padded_height, 24);
    assert_eq!(p444.y.blocks_w, 3);
    assert_eq!(p444.y.blocks_h, 3);
    assert_eq!(p444.cb.blocks_w, 3);
    assert_eq!(p444.cb.blocks_h, 3);
    let last_y_444 = &p444.y.blocks[8];
    assert!(
        (last_y_444[63] - corner_y).abs() < 1e-4,
        "17x23 S444 corner replicate Y={} vs {corner_y}",
        last_y_444[63]
    );
}

#[test]
fn req03_quant_tables_match_legacy_c_and_validate_bounds() {
    let q25 = QuantTables::from_quality(25).expect("q25");
    assert_eq!(q25.luma_u8, LEGACY_LUMINANCE_Q25);
    assert_eq!(q25.chroma_u8, LEGACY_CHROMINANCE_Q25);

    let q50 = QuantTables::from_quality(50).expect("q50");
    assert_eq!(q50.luma_u8, LEGACY_LUMINANCE_Q50);
    assert_eq!(q50.chroma_u8, LEGACY_CHROMINANCE_Q50);

    let q75 = QuantTables::from_quality(75).expect("q75");
    assert_eq!(q75.luma_u8, LEGACY_LUMINANCE_Q75);
    assert_eq!(q75.chroma_u8, LEGACY_CHROMINANCE_Q75);

    assert!(matches!(
        QuantTables::from_quality(0),
        Err(CompressorError::InvalidQuality(0))
    ));
    assert!(matches!(
        QuantTables::from_quality(101),
        Err(CompressorError::InvalidQuality(101))
    ));
}

#[test]
fn req04_dct_simd_vs_scalar_and_constant_block() {
    // 1,000 deterministic pseudo-random blocks
    let mut max_abs_diff = 0.0f32;
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..1000 {
        let mut scalar_blk = [0.0f32; 64];
        for v in &mut scalar_blk {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let byte = ((state >> 24) & 0xFF) as f32;
            *v = byte - 128.0;
        }
        let mut simd_blk = scalar_blk;
        dct_8x8_scalar(&mut scalar_blk);
        dct_8x8_simd(&mut simd_blk);

        for i in 0..64 {
            max_abs_diff = max_abs_diff.max((scalar_blk[i] - simd_blk[i]).abs());
        }
    }
    assert!(
        max_abs_diff < 1e-3,
        "max_abs_diff={max_abs_diff} exceeded 1e-3"
    );

    // Constant block c = 200.0 (with -128.0 shift already applied -> 72.0)
    let mut const_simd = [72.0f32; 64];
    let mut const_scalar = [72.0f32; 64];
    dct_8x8_simd(&mut const_simd);
    dct_8x8_scalar(&mut const_scalar);

    assert!(
        (const_simd[0] - 576.0).abs() < 1e-3,
        "SIMD DC={}, expected 576.0",
        const_simd[0]
    );
    assert!(
        (const_scalar[0] - 576.0).abs() < 1e-3,
        "Scalar DC={}, expected 576.0",
        const_scalar[0]
    );
    for idx in 1..64 {
        assert!(
            const_simd[idx].abs() < 1e-3,
            "SIMD AC[{idx}]={} >= 1e-3",
            const_simd[idx]
        );
        assert!(
            const_scalar[idx].abs() < 1e-3,
            "Scalar AC[{idx}]={} >= 1e-3",
            const_scalar[idx]
        );
    }
}
