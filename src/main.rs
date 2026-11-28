use clap::Parser;

mod cli;
mod commands;
mod core;
mod registry;

use crate::{
    cli::{command::CommandRunner, logger},
    commands::context::ExecutionContext,
    registry::{clap::ClapArgs, format::FormatRegistry},
};

fn main() {
    let app_registry = FormatRegistry::with_default();
    let cli = ClapArgs::parse();
    let ctx = ExecutionContext::new(app_registry, cli.quiet);

    logger::init(ctx.quiet);

    CommandRunner::run(cli, ctx);
}
