use std::path::PathBuf;

use crate::{
    commands::{Command, context::ExecutionContext},
    core::io,
    format_error, log_info,
    registry::{registered_converter::RegisteredConverter, registered_format::CodecOptions},
};

pub struct ConvertOptions {
    pub input: PathBuf,
    pub output: PathBuf,
    pub quality: u8,
    pub metadata: bool,
}

impl Command for ConvertOptions {
    fn execute(self: Box<Self>, ctx: &ExecutionContext) -> anyhow::Result<()> {
        let input = self.input;
        let output = self.output;

        let in_format = ctx
            .registry
            .get_format_for_path(input.as_path())
            .expect("Format is invalid to search in registry");
        let out_format = ctx
            .registry
            .get_format_for_path(output.as_path())
            .expect("Format is invalid to search in registry");

        log_info!(
            "Starting conversion {} -> {}",
            in_format.id().to_uppercase(),
            out_format.id().to_uppercase()
        );

        let opts = CodecOptions {
            quality: Some(self.quality),
            preserve_metadata: Some(self.metadata),
        };

        let parsed_input = in_format
            .deserialize(&io::read_file(&input, ctx.quiet), &opts)
            .expect(format_error!("Could not parse file"));
        let converter = ctx
            .registry
            .get_converter(in_format.id(), out_format.id())
            .expect("Converter not found in registry");

        let converted_content = match converter {
            RegisteredConverter::Forward(file_converter) => converter
                .convert(&parsed_input)
                .expect(format_error!("Conversion failed")),
            RegisteredConverter::Reverse(reverse_converter) => reverse_converter
                .reverse_convert(&parsed_input)
                .expect(format_error!("Reverse conversion failed")),
        };

        let serialized_output = out_format
            .serialize(&converted_content, &opts)
            .expect(format_error!("Could not serialize output"));
        io::write_file(&output, serialized_output, ctx.quiet);

        log_info!("Conversion completed!");
        Ok(())
    }
}
