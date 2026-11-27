use anyhow::Result;
use clap::Parser;
use once_cell::sync::OnceCell;

use crate::{
    cli::{
        clap::OffaCliArgs,
        commands::{
            convert::clap_convert_options::ConvertOptions,
            report::clap_report_options::ReportOptions,
        },
    },
    format_error,
};

#[derive(Clone, Debug)]
pub struct CliArgs {
    pub convert_options: Option<ConvertOptions>,
    pub report_options: Option<ReportOptions>,
    pub quiet: bool,
}

static CONVERTER_ARGS: OnceCell<CliArgs> = OnceCell::new();

pub fn parse_cli_args() -> Result<OffaCliArgs> {
    let cli = OffaCliArgs::parse();
    let args = CliArgs {
        convert_options: match &cli.command {
            crate::cli::clap::Commands::Convert(options) => Some(options.to_owned()),
            _ => None,
        },
        report_options: match &cli.command {
            crate::cli::clap::Commands::Report(options) => Some(options.to_owned()),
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
