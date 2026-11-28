use crate::{
    commands::context::ExecutionContext,
    registry::{
        clap::{ClapArgs, ClapCommands},
        subcommands::OffaClapCommand,
    },
};

pub struct CommandRunner {}

impl CommandRunner {
    fn execute<O: OffaClapCommand + 'static>(opt_cmd: O, ctx: &ExecutionContext) {
        opt_cmd
            .as_cmd()
            .execute(ctx)
            .expect("Command returned an error");
    }

    pub fn run(clap_args: ClapArgs, ctx: ExecutionContext) {
        match clap_args.command {
            ClapCommands::Convert(opts) => Self::execute(opts, &ctx),
            ClapCommands::Report(opts) => Self::execute(opts, &ctx),
        }
    }
}
