use crate::{
    cli::{self, commands::report::clap_report_options::ReportOptions},
    format_error,
    formats::base_format::FileFormat,
    io, log_info, registry,
};

pub fn report_clap_command(options: ReportOptions) {
    let cli = cli::parser::get_args();
    let input = &options.input;
    let in_format: &dyn FileFormat = registry::get_format(registry::get_file_extension(input));

    log_info!(
        "Generating report for {} file",
        in_format.id().to_uppercase()
    );

    let input_bytes = io::read_file(&input, cli.quiet);
    in_format
        .report(&input_bytes, options.clone())
        .expect(format_error!("Could not generate report"));

    println!();
    log_info!("Report end.");
}
