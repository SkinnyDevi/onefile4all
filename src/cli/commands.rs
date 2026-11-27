use anyhow::Result;

use crate::registry::command::OffaCliArgs;

pub mod convert;
pub mod report;

pub trait Command {
    fn execute(self: Box<Self>, ctx: OffaCliArgs) -> Result<()>;
}
