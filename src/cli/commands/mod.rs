use anyhow::Result;
use clap::{Parser, Subcommand};
use once_cell::sync::OnceCell;

use crate::{
    cli::commands::{convert::ConvertOptions, report::ReportOptions},
    format_error,
};

pub mod convert;
pub mod report;

#[derive(Parser)]
#[clap(
    name = "offa",
    about = "Universal format converter for most file types."
)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,

    /// Disable progress output flag
    #[clap(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Convert(convert::ConvertOptions),
    Report(report::ReportOptions),
}

#[derive(Clone, Debug)]
pub struct CliArgs {
    pub convert_options: Option<ConvertOptions>,
    pub report_options: Option<ReportOptions>,
    pub quiet: bool,
}

static CONVERTER_ARGS: OnceCell<CliArgs> = OnceCell::new();

pub fn parse_cli_args() -> Result<Cli> {
    let cli = Cli::parse();
    let args = CliArgs {
        convert_options: match &cli.command {
            Commands::Convert(options) => Some(options.to_owned()),
            _ => None,
        },
        report_options: match &cli.command {
            Commands::Report(options) => Some(options.to_owned()),
            _ => None,
        },
        quiet: cli.quiet,
    };

    CONVERTER_ARGS
        .set(args)
        .expect(format_error!("Could not set atomic CLI args!"));

    Ok(cli)
}

pub fn get_args() -> &'static CliArgs {
    CONVERTER_ARGS
        .get()
        .expect(format_error!("CLI args not initialized!"))
}
