use clap::Parser;

#[derive(Parser, Clone, Debug)]
pub struct ConvertOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: String,

    /// Output file path
    #[clap(short, long)]
    pub output: String,

    /// Enable lossless conversion (e.g., for JPEG to PNG)
    #[clap(long)]
    pub lossless: bool,

    /// Compression quality (0-100) for applicable formats
    #[clap(long, default_value = "85")]
    pub quality: u8,
}
