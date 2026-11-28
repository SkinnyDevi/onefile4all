use crate::cli::commands::report::clap_report_options::ReportCommand;
use crate::core::formats::base_format::FileFormat;
use crate::core::formats::byte_formatter;
use crate::core::formats::file_content::{Content, StructuredData, StructuredFormatExtras};
use anyhow::Result;

#[derive(Clone, Copy)]
pub struct JsonFileFormat;
impl FileFormat for JsonFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["json"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let input_str = str::from_utf8(input)
            .map_err(|e| anyhow::anyhow!("Could not convert bytes to str! ({})", e))?;

        if input_str.trim().starts_with('[') {
            let values: Vec<StructuredData> = serde_json::from_slice(input)
                .map_err(|e| anyhow::anyhow!("Error parsing JSON array! ({})", e))?;
            Ok(Content::Structured(
                StructuredData::Array(values),
                Some(StructuredFormatExtras::new()),
            ))
        } else {
            let parsed_json: StructuredData = serde_json::from_slice(input)
                .map_err(|e| anyhow::anyhow!("Malformed JSON! ({})", e))?;
            Ok(Content::Structured(
                parsed_json,
                Some(StructuredFormatExtras::new()),
            ))
        }
    }

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        match data {
            Content::Structured(json, _attrs) => serde_json::to_vec(json)
                .map_err(|e| anyhow::anyhow!("Could not serialize JSON! ({})", e)),
            _ => anyhow::bail!("Unhandled data fallback in JSON serialization!"),
        }
    }

    fn report(&self, input: &[u8], _options: &ReportCommand) -> Result<()> {
        let content = self.parse(input).expect("Failed to parse JSON for report!");
        let extras_opt = if let Content::Structured(_, attrs) = &content {
            attrs.clone()
        } else {
            None
        };

        println!("JSON Report:");
        println!(
            "- Input Size: {} bytes ({})",
            input.len(),
            byte_formatter::format_bytes(input.len() as u64)
        );

        match extras_opt {
            Some(extras) => {
                if let Some(schema) = extras.schema {
                    println!("- Schema: {}", schema);
                } else {
                    println!("- Schema: None");
                }
            }
            None => (),
        }

        Ok(())
    }
}
