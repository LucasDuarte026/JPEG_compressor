use rayon::prelude::*;

use crate::io::RgbFrame;
use crate::Subsampling;

#[derive(Debug, Clone)]
pub struct BlockPlane {
    pub blocks: Vec<[f32; 64]>,
    pub blocks_w: usize,
    pub blocks_h: usize,
}

#[derive(Debug, Clone)]
pub struct YCbCrPlanes {
    pub y: BlockPlane,
    pub cb: BlockPlane,
    pub cr: BlockPlane,
    pub padded_width: u32,
    pub padded_height: u32,
}

#[inline]
fn sample_rgb(data: &[u8], w: usize, h: usize, x: usize, y: usize) -> (f32, f32, f32) {
    let px = x.min(w - 1);
    let py = y.min(h - 1);
    let idx = (py * w + px) * 3;
    (
        f32::from(data[idx]),
        f32::from(data[idx + 1]),
        f32::from(data[idx + 2]),
    )
}

/// Converts a top-down `RgbFrame` into level-shifted (`-128.0`) `Y`, `Cb`, `Cr` 8x8 block planes
/// with replicate edge-padding to `16x16` (`S420`) or `8x8` (`S444`).
pub fn rgb_to_ycbcr_planes(frame: &RgbFrame, subsampling: Subsampling) -> YCbCrPlanes {
    let w = frame.width as usize;
    let h = frame.height as usize;
    if w == 0 || h == 0 {
        return YCbCrPlanes {
            y: BlockPlane {
                blocks: Vec::new(),
                blocks_w: 0,
                blocks_h: 0,
            },
            cb: BlockPlane {
                blocks: Vec::new(),
                blocks_w: 0,
                blocks_h: 0,
            },
            cr: BlockPlane {
                blocks: Vec::new(),
                blocks_w: 0,
                blocks_h: 0,
            },
            padded_width: 0,
            padded_height: 0,
        };
    }

    let align = match subsampling {
        Subsampling::S420 => 16u32,
        Subsampling::S444 => 8u32,
    };
    let padded_width = frame.width.div_ceil(align) * align;
    let padded_height = frame.height.div_ceil(align) * align;

    let y_bw = (padded_width / 8) as usize;
    let y_bh = (padded_height / 8) as usize;
    let data = &frame.data;

    let mut y_blocks = vec![[0.0f32; 64]; y_bw * y_bh];
    y_blocks
        .par_chunks_mut(y_bw)
        .enumerate()
        .for_each(|(by, row_blocks)| {
            let base_y = by * 8;
            for (bx, block) in row_blocks.iter_mut().enumerate() {
                let base_x = bx * 8;
                for dy in 0..8 {
                    let py = base_y + dy;
                    for dx in 0..8 {
                        let (r, g, b) = sample_rgb(data, w, h, base_x + dx, py);
                        block[dy * 8 + dx] = 0.299 * r + 0.587 * g + 0.114 * b - 128.0;
                    }
                }
            }
        });

    let (chr_bw, chr_bh) = match subsampling {
        Subsampling::S420 => ((padded_width / 16) as usize, (padded_height / 16) as usize),
        Subsampling::S444 => (y_bw, y_bh),
    };

    let mut cb_blocks = vec![[0.0f32; 64]; chr_bw * chr_bh];
    let mut cr_blocks = vec![[0.0f32; 64]; chr_bw * chr_bh];

    cb_blocks
        .par_iter_mut()
        .zip(cr_blocks.par_iter_mut())
        .enumerate()
        .for_each(|(idx, (cb_blk, cr_blk))| {
            let bx = idx % chr_bw;
            let by = idx / chr_bw;

            match subsampling {
                Subsampling::S420 => {
                    let base_x = bx * 16;
                    let base_y = by * 16;
                    for cy in 0..8 {
                        let py0 = base_y + cy * 2;
                        let py1 = py0 + 1;
                        for cx in 0..8 {
                            let px0 = base_x + cx * 2;
                            let px1 = px0 + 1;
                            let (r00, g00, b00) = sample_rgb(data, w, h, px0, py0);
                            let (r10, g10, b10) = sample_rgb(data, w, h, px1, py0);
                            let (r01, g01, b01) = sample_rgb(data, w, h, px0, py1);
                            let (r11, g11, b11) = sample_rgb(data, w, h, px1, py1);

                            let r = (r00 + r10 + r01 + r11) * 0.25;
                            let g = (g00 + g10 + g01 + g11) * 0.25;
                            let b = (b00 + b10 + b01 + b11) * 0.25;

                            let out_idx = cy * 8 + cx;
                            cb_blk[out_idx] = -0.168_736 * r - 0.331_264 * g + 0.5 * b;
                            cr_blk[out_idx] = 0.5 * r - 0.418_688 * g - 0.081_312 * b;
                        }
                    }
                }
                Subsampling::S444 => {
                    let base_x = bx * 8;
                    let base_y = by * 8;
                    for dy in 0..8 {
                        let py = base_y + dy;
                        for dx in 0..8 {
                            let (r, g, b) = sample_rgb(data, w, h, base_x + dx, py);
                            let out_idx = dy * 8 + dx;
                            cb_blk[out_idx] = -0.168_736 * r - 0.331_264 * g + 0.5 * b;
                            cr_blk[out_idx] = 0.5 * r - 0.418_688 * g - 0.081_312 * b;
                        }
                    }
                }
            }
        });

    YCbCrPlanes {
        y: BlockPlane {
            blocks: y_blocks,
            blocks_w: y_bw,
            blocks_h: y_bh,
        },
        cb: BlockPlane {
            blocks: cb_blocks,
            blocks_w: chr_bw,
            blocks_h: chr_bh,
        },
        cr: BlockPlane {
            blocks: cr_blocks,
            blocks_w: chr_bw,
            blocks_h: chr_bh,
        },
        padded_width,
        padded_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_padding_dimensions_and_neutral_gray() {
        let frame = RgbFrame {
            width: 17,
            height: 23,
            data: vec![128u8; 17 * 23 * 3],
        };
        let planes_420 = rgb_to_ycbcr_planes(&frame, Subsampling::S420);
        assert_eq!(planes_420.padded_width, 32);
        assert_eq!(planes_420.padded_height, 32);
        assert_eq!(planes_420.y.blocks_w, 4);
        assert_eq!(planes_420.y.blocks_h, 4);
        assert_eq!(planes_420.cb.blocks_w, 2);
        assert_eq!(planes_420.cb.blocks_h, 2);

        for &v in &planes_420.y.blocks[0] {
            assert!(v.abs() < 1e-4, "expected ~0.0, got {v}");
        }
        for &v in &planes_420.cb.blocks[0] {
            assert!(v.abs() < 1e-4, "expected ~0.0, got {v}");
        }

        let planes_444 = rgb_to_ycbcr_planes(&frame, Subsampling::S444);
        assert_eq!(planes_444.padded_width, 24);
        assert_eq!(planes_444.padded_height, 24);
        assert_eq!(planes_444.y.blocks.len(), 9);
        assert_eq!(planes_444.cb.blocks.len(), 9);
        assert_eq!(planes_444.cr.blocks.len(), 9);
    }
}
