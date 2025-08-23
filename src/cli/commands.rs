use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[clap(name = "uniconvert", about = "Universal format converter")]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,

    /// Disable progress output flag
    #[clap(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Convert {
        #[clap(short, long)]
        input: String,
        #[clap(short, long)]
        output: String,
    },
}

pub fn parse_cli_args() -> Result<Cli> {
    Ok(Cli::parse())
}
