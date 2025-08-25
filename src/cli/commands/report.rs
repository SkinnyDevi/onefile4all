use clap::Parser;

#[derive(Parser, Clone, Debug)]
pub struct ReportOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: String,

    #[clap(long, default_value = "false")]
    pub exif: bool,
}
