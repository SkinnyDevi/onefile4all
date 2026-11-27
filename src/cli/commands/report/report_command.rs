use crate::{
    cli::commands::{Command, report::clap_report_options::ReportCommand},
    format_error,
    formats::base_format::FileFormat,
    io, log_info,
    registry::{self, command::OffaCliArgs},
};

impl Command for ReportCommand {
    fn execute(self: Box<Self>, ctx: OffaCliArgs) -> anyhow::Result<()> {
        let input = self
            .input
            .to_str()
            .expect(format_error!("Invalid input path entered"));
        let in_format: &dyn FileFormat =
            registry::format::get_format(registry::format::get_file_extension(input));

        log_info!(
            "Generating report for {} file",
            in_format.id().to_uppercase()
        );

        let input_bytes = io::read_file(&input, ctx.quiet);
        in_format
            .report(&input_bytes, self.as_ref())
            .expect(format_error!("Could not generate report"));

        println!();
        log_info!("Report end.");
        Ok(())
    }
}
