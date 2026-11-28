use anyhow::Result;

use crate::core::context::ExecutionContext;

pub mod convert_command;
pub mod report_command;
pub trait Command {
    fn execute(self: Box<Self>, ctx: &ExecutionContext) -> Result<()>;
}
