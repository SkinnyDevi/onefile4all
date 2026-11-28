use clap::{Parser, Subcommand};

use crate::registry::subcommands::{convert::ClapConvertOptions, report::ClapReportOptions};

#[derive(Parser)]
#[clap(
    name = "offa",
    about = "Universal format converter for most file types."
)]
pub struct ClapArgs {
    #[clap(subcommand)]
    pub command: ClapCommands,
    /// Disable progress output flag
    #[clap(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum ClapCommands {
    Convert(ClapConvertOptions),
    Report(ClapReportOptions),
}
