use clap::{Parser, Subcommand};

use crate::cli::commands::{
    convert::clap_convert_options::ConvertOptions, report::clap_report_options::ReportOptions,
};

#[derive(Parser)]
#[clap(
    name = "offa",
    about = "Universal format converter for most file types."
)]
pub struct OffaCliArgs {
    #[clap(subcommand)]
    pub command: Commands,

    /// Disable progress output flag
    #[clap(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Convert(ConvertOptions),
    Report(ReportOptions),
}
