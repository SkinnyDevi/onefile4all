use anyhow::Result;

mod cli;
mod converters;
mod formats;
mod io;
mod registry;

use crate::cli::commands::convert::convert_command;
use crate::cli::commands::report::report_command;
use crate::cli::logger;

fn main() -> Result<()> {
    let cli = cli::parser::parse_cli_args()?;
    logger::init(cli.quiet);

    match cli.command {
        cli::clap::Commands::Convert(options) => convert_command::convert_clap_command(options),
        cli::clap::Commands::Report(options) => report_command::report_clap_command(options),
    }

    Ok(())
}
