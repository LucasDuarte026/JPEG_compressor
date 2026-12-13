mod cli;

use anyhow::{Context, Result};
use clap::Parser;
use jpeg_compressor_rs::{compress_to_jpeg, DctMode, EncoderConfig};

use crate::cli::Cli;

fn main() -> Result<()> {
    let args = Cli::parse();

    let config = EncoderConfig {
        quality: args.quality,
        subsampling: args.subsampling.into(),
        dct_mode: if args.scalar_dct {
            DctMode::Scalar
        } else {
            DctMode::Simd
        },
        fast_bmp: !args.no_fast_bmp,
        threads: args.threads,
    };

    let stats = compress_to_jpeg(
        &args.input,
        &args.output,
        &config,
        args.legacy_bin.as_deref(),
    )
    .with_context(|| {
        format!(
            "failed to compress '{}' to '{}'",
            args.input.display(),
            args.output.display()
        )
    })?;

    if !args.quiet {
        println!(
            "Compressed {}x{} (padded {}x{}, {} Y blocks, {} chroma blocks) -> {} ({} bytes)",
            stats.width,
            stats.height,
            stats.padded_width,
            stats.padded_height,
            stats.blocks_y,
            stats.blocks_chr,
            args.output.display(),
            stats.output_bytes
        );
    }

    Ok(())
}
