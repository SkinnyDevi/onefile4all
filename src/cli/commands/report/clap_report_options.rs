use std::path::PathBuf;

use clap::Parser;

pub struct ReportCommand {
    pub input: PathBuf,
    pub metadata: bool,
}

#[derive(Parser, Clone, Debug)]
pub struct ClapReportOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: PathBuf,
    // Report any metadata existing in file (EXIF, iTXt, ICC profiles, ...)
    #[clap(long, default_value = "false")]
    pub metadata: bool,
}
