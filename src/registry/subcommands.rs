use crate::commands::Command;

pub mod convert;
pub mod report;

pub trait OffaClapCommand {
    fn as_cmd(&self) -> Box<dyn Command>;
}
