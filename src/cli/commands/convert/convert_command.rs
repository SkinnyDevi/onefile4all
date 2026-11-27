use crate::{
    cli::commands::{Command, convert::clap_convert_options::ConvertCommand},
    format_error,
    formats::base_format::FileFormat,
    io, log_info,
    registry::{self, command::OffaCliArgs},
};

impl Command for ConvertCommand {
    fn execute(self: Box<Self>, ctx: OffaCliArgs) -> anyhow::Result<()> {
        let input = self
            .input
            .to_str()
            .expect(format_error!("Invalid input path entered"));
        let output = self
            .output
            .to_str()
            .expect(format_error!("Invalid output path entered"));

        let in_format: &dyn FileFormat =
            registry::format::get_format(registry::format::get_file_extension(&input));
        let out_format: &dyn FileFormat =
            registry::format::get_format(registry::format::get_file_extension(&output));

        log_info!(
            "Starting conversion {} -> {}",
            in_format.id().to_uppercase(),
            out_format.id().to_uppercase()
        );

        let parsed_input = in_format
            .parse(&io::read_file(&input, ctx.quiet))
            .expect(format_error!("Could not parse file"));
        let converter = registry::format::get_converter(in_format, out_format);
        let converted_content =
            match registry::format::is_reverse_conversion(in_format, out_format, converter) {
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
        io::write_file(&output, serialized_output, ctx.quiet);

        log_info!("Conversion completed!");
        Ok(())
    }
}
