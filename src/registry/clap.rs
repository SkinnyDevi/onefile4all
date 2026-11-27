use anyhow::Result;
use clap::Parser;

use crate::registry::command::{ClapCommands, OffaCliArgs};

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

pub fn parse_cli_args(_cli: ClapArgs) -> Result<OffaCliArgs> {
    let args = OffaCliArgs {
        convert_options: todo!(),
        report_options: todo!(),
        quiet: todo!(),
    };

    Ok(args)
}
