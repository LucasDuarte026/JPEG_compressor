use crate::huffman::{encode_block_coeffs, BitWriter, HuffmanCode, HuffmanTables};

fn encode_plane(
    blocks: &[[i32; 64]],
    dc_table: &[HuffmanCode; 12],
    ac_table: &[HuffmanCode; 256],
) -> Vec<u8> {
    let mut writer = BitWriter::with_capacity(blocks.len() * 8);
    let mut prev_dc = 0i32;
    for blk in blocks {
        encode_block_coeffs(blk, &mut prev_dc, dc_table, ac_table, &mut writer);
    }
    writer.flush();
    writer.into_bytes()
}

/// Encodes quantized `Y`, `Cb`, `Cr` planes into the 32-byte `JHFF` header + planar
/// Huffman bitstreams compatible with `legacy_c`.
pub fn encode_legacy_jhff(
    orig_width: u32,
    orig_height: u32,
    q_y: &[[i32; 64]],
    q_cb: &[[i32; 64]],
    q_cr: &[[i32; 64]],
) -> Vec<u8> {
    let tables = HuffmanTables::standard();
    let bytes_y = encode_plane(q_y, &tables.dc_luma, &tables.ac_luma);
    let bytes_cb = encode_plane(q_cb, &tables.dc_chroma, &tables.ac_chroma);
    let bytes_cr = encode_plane(q_cr, &tables.dc_chroma, &tables.ac_chroma);

    let mut out = Vec::with_capacity(32 + bytes_y.len() + bytes_cb.len() + bytes_cr.len());
    out.extend_from_slice(b"JHFF");
    out.extend_from_slice(&orig_width.to_le_bytes());
    out.extend_from_slice(&orig_height.to_le_bytes());
    out.extend_from_slice(&(q_y.len() as u32).to_le_bytes());
    out.extend_from_slice(&(q_cb.len() as u32).to_le_bytes());
    out.extend_from_slice(&(bytes_y.len() as u32).to_le_bytes());
    out.extend_from_slice(&(bytes_cb.len() as u32).to_le_bytes());
    out.extend_from_slice(&(bytes_cr.len() as u32).to_le_bytes());
    out.extend_from_slice(&bytes_y);
    out.extend_from_slice(&bytes_cb);
    out.extend_from_slice(&bytes_cr);
    out
}
