use crate::huffman::{
    encode_block_coeffs, BitWriter, HuffmanTables, STD_CHROMA_AC_BITS, STD_CHROMA_AC_VALS,
    STD_CHROMA_DC_BITS, STD_CHROMA_DC_VALS, STD_LUMA_AC_BITS, STD_LUMA_AC_VALS, STD_LUMA_DC_BITS,
    STD_LUMA_DC_VALS, ZIGZAG_ORDER,
};
use crate::quant::QuantTables;
use crate::{CompressorError, Subsampling};

fn write_u16_be(out: &mut Vec<u8>, val: u16) {
    out.extend_from_slice(&val.to_be_bytes());
}

fn write_dqt(out: &mut Vec<u8>, table_id: u8, table: &[u8; 64]) {
    out.extend_from_slice(&[0xFF, 0xDB]);
    write_u16_be(out, 67);
    out.push(table_id & 0x0F);
    for &zz in &ZIGZAG_ORDER {
        out.push(table[zz]);
    }
}

fn write_dht(out: &mut Vec<u8>, tc_th: u8, bits: &[u8; 16], vals: &[u8]) {
    out.extend_from_slice(&[0xFF, 0xC4]);
    write_u16_be(out, (3 + 16 + vals.len()) as u16);
    out.push(tc_th);
    out.extend_from_slice(bits);
    out.extend_from_slice(vals);
}

/// Encodes quantized `Y`, `Cb`, `Cr` 8x8 block planes into a standard Baseline DCT JFIF (`.jpg`) byte stream.
#[allow(clippy::too_many_arguments)]
pub fn encode_jfif(
    width: u32,
    height: u32,
    subsampling: Subsampling,
    quant: &QuantTables,
    q_y: &[[i32; 64]],
    q_cb: &[[i32; 64]],
    q_cr: &[[i32; 64]],
    blocks_w_y: usize,
    blocks_h_y: usize,
    blocks_w_c: usize,
) -> Result<Vec<u8>, CompressorError> {
    if width == 0 || height == 0 || width > u32::from(u16::MAX) || height > u32::from(u16::MAX) {
        return Err(CompressorError::InvalidDimensions { width, height });
    }

    let blocks_h_c = match subsampling {
        Subsampling::S420 => {
            if !blocks_w_y.is_multiple_of(2) || !blocks_h_y.is_multiple_of(2) {
                return Err(CompressorError::InvalidInput(
                    "4:2:0 luma block grid must have even dimensions".to_string(),
                ));
            }
            blocks_h_y / 2
        }
        Subsampling::S444 => blocks_h_y,
    };

    if q_y.len() < blocks_w_y * blocks_h_y
        || q_cb.len() < blocks_w_c * blocks_h_c
        || q_cr.len() < blocks_w_c * blocks_h_c
    {
        return Err(CompressorError::InvalidInput(
            "quantized block buffers smaller than expected grid".to_string(),
        ));
    }

    let mut out = Vec::with_capacity(1024 + q_y.len() * 8);

    // SOI
    out.extend_from_slice(&[0xFF, 0xD8]);

    // APP0 (JFIF 1.01)
    out.extend_from_slice(&[0xFF, 0xE0]);
    write_u16_be(&mut out, 16);
    out.extend_from_slice(b"JFIF\0");
    out.extend_from_slice(&[0x01, 0x01, 0x00]); // version 1.01, units = 0
    write_u16_be(&mut out, 1); // Xdensity
    write_u16_be(&mut out, 1); // Ydensity
    out.extend_from_slice(&[0x00, 0x00]); // no thumbnail

    // DQT (table 0 = luma, table 1 = chroma) in zig-zag order
    write_dqt(&mut out, 0, &quant.luma_u8);
    write_dqt(&mut out, 1, &quant.chroma_u8);

    // SOF0 (Baseline DCT) with original unpadded dimensions
    out.extend_from_slice(&[0xFF, 0xC0]);
    write_u16_be(&mut out, 17);
    out.push(8); // 8-bit precision
    write_u16_be(&mut out, height as u16);
    write_u16_be(&mut out, width as u16);
    out.push(3); // 3 components

    let y_sampling = match subsampling {
        Subsampling::S420 => 0x22,
        Subsampling::S444 => 0x11,
    };
    out.extend_from_slice(&[1, y_sampling, 0]);
    out.extend_from_slice(&[2, 0x11, 1]);
    out.extend_from_slice(&[3, 0x11, 1]);

    // DHT (Annex K standard tables)
    write_dht(&mut out, 0x00, &STD_LUMA_DC_BITS, &STD_LUMA_DC_VALS);
    write_dht(&mut out, 0x10, &STD_LUMA_AC_BITS, &STD_LUMA_AC_VALS);
    write_dht(&mut out, 0x01, &STD_CHROMA_DC_BITS, &STD_CHROMA_DC_VALS);
    write_dht(&mut out, 0x11, &STD_CHROMA_AC_BITS, &STD_CHROMA_AC_VALS);

    // SOS
    out.extend_from_slice(&[0xFF, 0xDA]);
    write_u16_be(&mut out, 12);
    out.push(3);
    out.extend_from_slice(&[1, 0x00]); // Y: DC 0, AC 0
    out.extend_from_slice(&[2, 0x11]); // Cb: DC 1, AC 1
    out.extend_from_slice(&[3, 0x11]); // Cr: DC 1, AC 1
    out.extend_from_slice(&[0x00, 0x3F, 0x00]); // Ss=0, Se=63, AhAl=0

    // Entropy-coded interleaved MCU scan
    let tables = HuffmanTables::standard();
    let mut writer = BitWriter::with_capacity(q_y.len() * 8);
    let mut prev_dc_y = 0i32;
    let mut prev_dc_cb = 0i32;
    let mut prev_dc_cr = 0i32;

    match subsampling {
        Subsampling::S420 => {
            for mcu_y in 0..blocks_h_c {
                for mcu_x in 0..blocks_w_c {
                    let y00 = (2 * mcu_y) * blocks_w_y + (2 * mcu_x);
                    let y01 = y00 + 1;
                    let y10 = (2 * mcu_y + 1) * blocks_w_y + (2 * mcu_x);
                    let y11 = y10 + 1;
                    let c_idx = mcu_y * blocks_w_c + mcu_x;

                    encode_block_coeffs(
                        &q_y[y00],
                        &mut prev_dc_y,
                        &tables.dc_luma,
                        &tables.ac_luma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_y[y01],
                        &mut prev_dc_y,
                        &tables.dc_luma,
                        &tables.ac_luma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_y[y10],
                        &mut prev_dc_y,
                        &tables.dc_luma,
                        &tables.ac_luma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_y[y11],
                        &mut prev_dc_y,
                        &tables.dc_luma,
                        &tables.ac_luma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_cb[c_idx],
                        &mut prev_dc_cb,
                        &tables.dc_chroma,
                        &tables.ac_chroma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_cr[c_idx],
                        &mut prev_dc_cr,
                        &tables.dc_chroma,
                        &tables.ac_chroma,
                        &mut writer,
                    );
                }
            }
        }
        Subsampling::S444 => {
            for by in 0..blocks_h_y {
                for bx in 0..blocks_w_y {
                    let y_idx = by * blocks_w_y + bx;
                    let c_idx = by * blocks_w_c + bx;

                    encode_block_coeffs(
                        &q_y[y_idx],
                        &mut prev_dc_y,
                        &tables.dc_luma,
                        &tables.ac_luma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_cb[c_idx],
                        &mut prev_dc_cb,
                        &tables.dc_chroma,
                        &tables.ac_chroma,
                        &mut writer,
                    );
                    encode_block_coeffs(
                        &q_cr[c_idx],
                        &mut prev_dc_cr,
                        &tables.dc_chroma,
                        &tables.ac_chroma,
                        &mut writer,
                    );
                }
            }
        }
    }

    writer.flush();
    out.extend_from_slice(&writer.into_bytes());

    // EOI
    out.extend_from_slice(&[0xFF, 0xD9]);
    Ok(out)
}
