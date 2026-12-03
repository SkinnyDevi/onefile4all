use anyhow::Result;

pub mod context;
pub mod convert_command;
pub mod report_command;

pub trait Command {
    fn execute(&self, ctx: &context::ExecutionContext) -> Result<()>;
}
