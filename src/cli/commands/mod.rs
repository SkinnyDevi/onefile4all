use anyhow::Result;
use clap::{Parser, Subcommand};
use once_cell::sync::OnceCell;

use crate::{cli::commands::convert::ConvertOptions, format_error};

pub mod convert;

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
}

#[derive(Clone, Debug)]
pub struct CliArgs {
    pub convert_options: Option<ConvertOptions>,
    pub quiet: bool,
}

static CONVERTER_ARGS: OnceCell<CliArgs> = OnceCell::new();

pub fn parse_cli_args() -> Result<Cli> {
    let cli = Cli::parse();
    let args = CliArgs {
        convert_options: match &cli.command {
            Commands::Convert(options) => Some(options.to_owned()),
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
