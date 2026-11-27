use std::path::PathBuf;

use clap::Parser;

pub struct ConvertCommand {
    pub input: PathBuf,
    pub output: PathBuf,
    pub quality: u8,
    pub metadata: bool,
}

#[derive(Parser, Clone, Debug)]
pub struct ClapConvertOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: PathBuf,
    /// Output file path
    #[clap(short, long)]
    pub output: PathBuf,
    /// Compression quality (0-100) for applicable formats
    #[clap(long, default_value = "85")]
    pub quality: u8,
    // Preserve any metadata existing in file (EXIF, iTXt, ICC profiles, ...)
    #[clap(long, default_value = "false")]
    pub metadata: bool,
}
