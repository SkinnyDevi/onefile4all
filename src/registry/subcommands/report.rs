use std::path::PathBuf;

use clap::Parser;

use crate::{commands::report_command::ReportOptions, registry::subcommands::OffaClapCommand};

#[derive(Parser, Clone, Debug)]
pub struct ClapReportOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: PathBuf,
    // Report any metadata existing in file (EXIF, iTXt, ICC profiles, ...)
    #[clap(long, default_value = "false")]
    pub metadata: bool,
}

impl OffaClapCommand for ClapReportOptions {
    fn as_cmd(&self) -> Box<dyn crate::commands::Command> {
        Box::new(ReportOptions {
            input: self.input.to_owned(),
            metadata: self.metadata,
        })
    }
}
