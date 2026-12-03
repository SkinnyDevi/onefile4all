use std::path::PathBuf;

use crate::{
    commands::{Command, context::ExecutionContext},
    core::io,
    format_error, log_info,
};

pub struct ReportOptions {
    pub input: PathBuf,
    pub metadata: bool,
}

impl Command for ReportOptions {
    fn execute(&self, ctx: &ExecutionContext) -> anyhow::Result<()> {
        let input = &self.input;
        let in_format = ctx
            .registry
            .get_format_for_path(input.as_path())
            .expect("Format not found in registry");

        log_info!(
            "Generating report for {} file",
            in_format.id().to_uppercase()
        );

        let input_bytes = io::read_file(input, ctx.quiet);
        let report_output = in_format
            .report(&input_bytes)
            .expect(format_error!("Could not generate report"));

        let _ = in_format.print_report(&report_output);

        println!();
        log_info!("Report end.");
        Ok(())
    }
}
