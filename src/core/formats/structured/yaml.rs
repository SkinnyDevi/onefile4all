use anyhow::Result;

use crate::core::formats::{
    byte_formatter,
    file_content::{Content, StructuredData},
    file_format::FileFormat,
    serial::{Deserializer, Serializer},
    structured::{
        base_format::StructuredFileFormat,
        reporting::{StructuredFileReport, StructuredFileReportPrinter, StructuredReportOutput},
    },
};

#[derive(Clone, Copy)]
pub struct YamlStructuredFileFormat;

impl Serializer for YamlStructuredFileFormat {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        match data {
            Content::Structured(yaml, _attrs) => Ok(Vec::from(
                serde_yaml::to_string(yaml)
                    .expect("Could not serialize YAML!")
                    .as_bytes(),
            )),
            _ => anyhow::bail!("Unhandled data fallthrough in YAML serialization!"),
        }
    }
}

impl Deserializer for YamlStructuredFileFormat {
    fn deserialize(&self, input: &[u8]) -> Result<Content> {
        let converted_str = str::from_utf8(input).expect("Could not convert bytes to str!");
        let parsed_yaml: Result<StructuredData, serde_yaml::Error> =
            serde_yaml::from_str(converted_str);

        match parsed_yaml {
            Ok(yaml) => Ok(Content::Structured(yaml, None)),
            Err(e) => anyhow::bail!("Malformed YAML! ({})", e),
        }
    }
}

impl StructuredFileReport for YamlStructuredFileFormat {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput> {
        let content = self
            .deserialize(input)
            .expect("Failed to parse YAML for report!");
        let extras_opt = if let Content::Structured(_, attrs) = &content {
            attrs.clone()
        } else {
            None
        };

        Ok(StructuredReportOutput {
            format: self.id().to_owned(),
            input_bytes: input.len(),
            extras: extras_opt,
            content,
        })
    }
}

impl StructuredFileReportPrinter for YamlStructuredFileFormat {
    fn print_report(&self, report: &StructuredReportOutput) -> Result<()> {
        let file_content = if let Content::Structured(yaml, ..) = &report.content {
            serde_yaml::to_value(yaml)
                .expect("Failed to extract YAML content for report!")
                .as_mapping()
                .cloned()
                .unwrap_or_default()
        } else {
            anyhow::bail!("Failed to extract YAML content for report!");
        };

        println!("YAML Report:");
        println!(
            "- Input Size: {} bytes ({})",
            report.input_bytes,
            byte_formatter::format_bytes(report.input_bytes)
        );
        println!(
            "- Keys: {:?}",
            file_content.into_keys().collect::<Vec<_>>().len()
        );

        Ok(())
    }
}

impl FileFormat for YamlStructuredFileFormat {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["yaml", "yml"]
    }
}

impl StructuredFileFormat for YamlStructuredFileFormat {}
