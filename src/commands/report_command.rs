use std::path::PathBuf;

use crate::{
    commands::Command,
    core::{context::ExecutionContext, formats::base_format::FileFormat, io},
    format_error, log_info, registry,
};

pub struct ReportCommand {
    pub input: PathBuf,
    pub metadata: bool,
}

impl Command for ReportCommand {
    fn execute(self: Box<Self>, ctx: &ExecutionContext) -> anyhow::Result<()> {
        let input = self.input;
        let in_format: &dyn FileFormat =
            registry::format::get_format(registry::format::get_file_extension(&input));

        log_info!(
            "Generating report for {} file",
            in_format.id().to_uppercase()
        );

        let input_bytes = io::read_file(&input, ctx.quiet);
        in_format
            .report(&input_bytes, &self)
            .expect(format_error!("Could not generate report"));

        println!();
        log_info!("Report end.");
        Ok(())
    }
}
