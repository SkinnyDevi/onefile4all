use anyhow::Result;
use clap::Parser;

mod cli;
mod converters;
mod formats;
mod io;
mod registry;

use crate::{cli::logger, registry::clap::ClapArgs};

fn main() -> Result<()> {
    let cli = ClapArgs::parse();
    let args = registry::clap::parse_cli_args(cli).expect("Could not parse cli args!");
    logger::init(args.quiet);

    Ok(())
}
