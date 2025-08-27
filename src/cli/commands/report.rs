use clap::Parser;

#[derive(Parser, Clone, Debug)]
pub struct ReportOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: String,

    // Report any metadata existing in file (EXIF, iTXt, ICC profiles, ...)
    #[clap(long, default_value = "false")]
    pub metadata: bool,
}
