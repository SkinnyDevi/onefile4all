use anyhow::Result;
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

#[derive(Clone, Debug)]
pub struct OffaCliArgs {
    pub convert_options: Option<ClapConvertOptions>,
    pub report_options: Option<ClapReportOptions>,
    pub quiet: bool,
}

pub fn parse_cli_args(_cli: ClapArgs) -> Result<OffaCliArgs> {
    let args = OffaCliArgs {
        convert_options: todo!(),
        report_options: todo!(),
        quiet: todo!(),
    };

    Ok(args)
}
