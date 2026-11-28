use anyhow::Result;

mod context;
mod convert_command;
mod report_command;

pub trait Command {
    fn execute(self: Box<Self>, ctx: &context::ExecutionContext) -> Result<()>;
}
