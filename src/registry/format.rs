use std::collections::HashMap;
use std::path::PathBuf;

use lazy_static::lazy_static;

use crate::core::converters::base_converter::FileConverter;
use crate::core::converters::jpeg_to_png::JpegToPngFileConverter;
use crate::core::converters::json_to_yaml::JsonToYamlFileConverter;
use crate::core::formats::base_format::FileFormat;
use crate::core::formats::image::jpeg::JpegFileFormat;
use crate::core::formats::image::png::PngFileFormat;
use crate::core::formats::structured::json::JsonFileFormat;
use crate::core::formats::structured::yaml::YamlFileFormat;
use crate::format_error;

lazy_static! {
    static ref FORMAT_REGISTRY: HashMap<&'static str, &'static dyn FileFormat> = {
        let mut registry = HashMap::new();
        let formats: Vec<&'static dyn FileFormat> = vec![
            &JsonFileFormat as &dyn FileFormat,
            &YamlFileFormat as &dyn FileFormat,
            &JpegFileFormat as &dyn FileFormat,
            &PngFileFormat as &dyn FileFormat,
        ];

        for format in formats {
            for ext in format.valid_formats() {
                registry.insert(ext, format);
            }
        }

        registry
    };
    static ref CONVERTER_REGISTRY: Vec<&'static dyn FileConverter> = vec![
        &JsonToYamlFileConverter as &dyn FileConverter,
        &JpegToPngFileConverter as &dyn FileConverter
    ];
}

pub fn get_file_extension(file_path: &PathBuf) -> &str {
    file_path
        .extension()
        .and_then(|ext| ext.to_str())
        .expect(format_error!("File path has no extension!"))
}

pub fn get_format(extension: &str) -> &dyn FileFormat {
    FORMAT_REGISTRY
        .get(extension)
        .cloned()
        .expect(format_error!("Format not found in registry!"))
}

pub fn is_reverse_conversion(
    input_format: &dyn FileFormat,
    output_format: &dyn FileFormat,
    converter: &'static dyn FileConverter,
) -> bool {
    if converter.source_id() == input_format.id() && converter.target_id() == output_format.id() {
        return false;
    }

    converter.is_bidirectional()
        && converter.source_id() == output_format.id()
        && converter.target_id() == input_format.id()
}

pub fn get_converter(
    input_format: &dyn FileFormat,
    output_format: &dyn FileFormat,
) -> &'static dyn FileConverter {
    CONVERTER_REGISTRY
        .iter()
        .find(|&&c| {
            (c.source_id() == input_format.id() && c.target_id() == output_format.id())
                || (c.is_bidirectional()
                    && c.source_id() == output_format.id()
                    && c.target_id() == input_format.id())
        })
        .copied() // Converts Option<&&'static dyn FileConverter> to Option<&'static dyn FileConverter>
        .expect(format_error!(
            "No converter found for the formats specified!"
        ))
}
