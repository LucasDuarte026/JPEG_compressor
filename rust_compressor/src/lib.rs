use std::path::Path;

pub mod color;
pub mod dct;
pub mod huffman;
pub mod io;
pub mod jfif;
pub mod legacy_jhff;
pub mod quant;

#[derive(Debug, thiserror::Error)]
pub enum CompressorError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Image decode/encode error: {0}")]
    Image(#[from] image::ImageError),

    #[error("Invalid image dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },

    #[error("Invalid quality {0}: must be in 1..=100")]
    InvalidQuality(u8),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subsampling {
    S420,
    S444,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DctMode {
    Simd,
    Scalar,
}

#[derive(Debug, Clone)]
pub struct EncoderConfig {
    pub quality: u8,
    pub subsampling: Subsampling,
    pub dct_mode: DctMode,
    pub fast_bmp: bool,
    pub threads: Option<usize>,
}

impl Default for EncoderConfig {
    fn default() -> Self {
        Self {
            quality: 75,
            subsampling: Subsampling::S420,
            dct_mode: DctMode::Simd,
            fast_bmp: true,
            threads: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompressionStats {
    pub width: u32,
    pub height: u32,
    pub padded_width: u32,
    pub padded_height: u32,
    pub blocks_y: usize,
    pub blocks_chr: usize,
    pub output_bytes: usize,
}

fn run_compression_pipeline(
    input_path: &Path,
    output_path: &Path,
    config: &EncoderConfig,
    quant: &quant::QuantTables,
    legacy_bin_path: Option<&Path>,
) -> Result<CompressionStats, CompressorError> {
    let frame = io::load_rgb_image(input_path, config.fast_bmp)?;
    let planes = color::rgb_to_ycbcr_planes(&frame, config.subsampling);

    let q_y = dct::transform_and_quantize_plane(&planes.y, &quant.luma_recip, config.dct_mode);
    let q_cb = dct::transform_and_quantize_plane(&planes.cb, &quant.chroma_recip, config.dct_mode);
    let q_cr = dct::transform_and_quantize_plane(&planes.cr, &quant.chroma_recip, config.dct_mode);

    let jfif_bytes = jfif::encode_jfif(
        frame.width,
        frame.height,
        config.subsampling,
        quant,
        &q_y,
        &q_cb,
        &q_cr,
        planes.y.blocks_w,
        planes.y.blocks_h,
        planes.cb.blocks_w,
    )?;

    std::fs::write(output_path, &jfif_bytes)?;

    if let Some(bin_path) = legacy_bin_path {
        let jhff_bytes =
            legacy_jhff::encode_legacy_jhff(frame.width, frame.height, &q_y, &q_cb, &q_cr);
        std::fs::write(bin_path, &jhff_bytes)?;
    }

    Ok(CompressionStats {
        width: frame.width,
        height: frame.height,
        padded_width: planes.padded_width,
        padded_height: planes.padded_height,
        blocks_y: q_y.len(),
        blocks_chr: q_cb.len(),
        output_bytes: jfif_bytes.len(),
    })
}

/// Compresses an input image into a Baseline JFIF `.jpg` file (and optionally a legacy `JHFF` `.bin`).
pub fn compress_to_jpeg(
    input_path: &Path,
    output_path: &Path,
    config: &EncoderConfig,
    legacy_bin_path: Option<&Path>,
) -> Result<CompressionStats, CompressorError> {
    let quant = quant::QuantTables::from_quality(config.quality)?;

    if let Some(threads) = config.threads.filter(|&t| t > 0) {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map_err(|err| {
                CompressorError::InvalidInput(format!("failed to build rayon thread pool: {err}"))
            })?;
        pool.install(|| {
            run_compression_pipeline(input_path, output_path, config, &quant, legacy_bin_path)
        })
    } else {
        run_compression_pipeline(input_path, output_path, config, &quant, legacy_bin_path)
    }
}
