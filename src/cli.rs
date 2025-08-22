use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[clap(name = "uniconvert", about = "Universal format converter")]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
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

pub fn parse_args() -> Result<Cli> {
    Ok(Cli::parse())
}
