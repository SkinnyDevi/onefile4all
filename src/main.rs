use std::{
    fs::File,
    io::{Read, Write},
};

use anyhow::Result;

use crate::formats::base_format::FileFormat;

mod cli;
mod converters;
mod formats;
mod registry;

fn read_file(file_path: &str) -> Vec<u8> {
    let mut file = File::open(file_path).expect("File path does not exist or inaccessible!");
    let mut bytes: Vec<u8> = Vec::new();
    let _ = file.read_to_end(&mut bytes);
    bytes
}

fn write_file(file_path: &str, content: &str) {
    let mut file = File::create(file_path).expect("Could not open to output file!");
    file.write_all(content.as_bytes())
        .expect("Could not write to output file!");
}

fn main() -> Result<()> {
    let cli = cli::parse_args()?;

    match cli.command {
        cli::Commands::Convert { input, output } => {
            let in_format: &dyn FileFormat =
                registry::get_format(registry::get_file_extension(&input));
            let out_format: &dyn FileFormat =
                registry::get_format(registry::get_file_extension(&output));

            let parsed_input = in_format
                .parse(&read_file(&input))
                .expect("Could not parse file");
            let converter = registry::get_converter(in_format, out_format);
            let converted_content =
                match registry::is_reverse_conversion(in_format, out_format, converter) {
                    false => converter
                        .convert(&parsed_input)
                        .expect("Conversion failed!"),
                    true => converter
                        .reverse_convert(&parsed_input)
                        .expect("Reverse conversion failed!"),
                };

            let serialized_output = out_format
                .serialize(&converted_content)
                .expect("Could not serialize output!");
            write_file(&output, &serialized_output);
        }
    }

    println!("Conversion completed!");

    Ok(())
}
