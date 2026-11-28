use anyhow::Result;
use clap::Parser;

mod cli;
mod commands;
mod core;
mod registry;

use crate::{
    cli::logger,
    registry::{clap::ClapArgs, format::FormatRegistry},
};

fn main() -> Result<()> {
    FormatRegistry::with_default();
    let cli = ClapArgs::parse();
    let args = registry::clap::parse_cli_args(cli).expect("Could not parse cli args!");
    logger::init(args.quiet);

    Ok(())
}
