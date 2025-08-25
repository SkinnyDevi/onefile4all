use anyhow::Result;

mod cli;
mod converters;
mod formats;
mod io;
mod registry;

use crate::cli::logger;
use crate::formats::base_format::FileFormat;

fn main() -> Result<()> {
    let cli = cli::commands::parse_cli_args()?;
    logger::init(cli.quiet);

    match cli.command {
        cli::commands::Commands::Convert(options) => {
            let input = options.input;
            let output = options.output;

            let in_format: &dyn FileFormat =
                registry::get_format(registry::get_file_extension(&input));
            let out_format: &dyn FileFormat =
                registry::get_format(registry::get_file_extension(&output));

            log_info!(
                "Starting conversion {} -> {}",
                in_format.id().to_uppercase(),
                out_format.id().to_uppercase()
            );

            let parsed_input = in_format
                .parse(&io::read_file(&input, cli.quiet))
                .expect(format_error!("Could not parse file"));
            let converter = registry::get_converter(in_format, out_format);
            let converted_content =
                match registry::is_reverse_conversion(in_format, out_format, converter) {
                    false => converter
                        .convert(&parsed_input)
                        .expect(format_error!("Conversion failed")),
                    true => converter
                        .reverse_convert(&parsed_input)
                        .expect(format_error!("Reverse conversion failed")),
                };

            let serialized_output = out_format
                .serialize(&converted_content)
                .expect(format_error!("Could not serialize output"));
            io::write_file(&output, serialized_output, cli.quiet);

            log_info!("Conversion completed!");
        }
        cli::commands::Commands::Report(options) => {
            let input = &options.input;
            let in_format: &dyn FileFormat =
                registry::get_format(registry::get_file_extension(input));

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
    }

    Ok(())
}
