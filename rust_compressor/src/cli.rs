use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use jpeg_compressor_rs::Subsampling;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum SubsamplingArg {
    #[value(name = "420")]
    S420,
    #[value(name = "444")]
    S444,
}

impl From<SubsamplingArg> for Subsampling {
    fn from(arg: SubsamplingArg) -> Self {
        match arg {
            SubsamplingArg::S420 => Subsampling::S420,
            SubsamplingArg::S444 => Subsampling::S444,
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "jpeg-rust",
    version,
    about = "High-performance Baseline JPEG compressor"
)]
pub struct Cli {
    #[arg(short = 'i', long, value_name = "PATH")]
    pub input: PathBuf,

    #[arg(short = 'o', long, value_name = "PATH")]
    pub output: PathBuf,

    #[arg(
        short = 'q',
        long,
        default_value_t = 75,
        value_parser = clap::value_parser!(u8).range(1..=100),
        value_name = "1..=100"
    )]
    pub quality: u8,

    #[arg(short = 's', long, value_enum, default_value_t = SubsamplingArg::S420)]
    pub subsampling: SubsamplingArg,

    #[arg(long, value_name = "PATH")]
    pub legacy_bin: Option<PathBuf>,

    #[arg(long, value_name = "N")]
    pub threads: Option<usize>,

    #[arg(long)]
    pub no_fast_bmp: bool,

    #[arg(long)]
    pub scalar_dct: bool,

    #[arg(long)]
    pub quiet: bool,
}
