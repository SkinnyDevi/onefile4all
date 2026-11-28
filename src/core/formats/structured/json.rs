use anyhow::Result;

use crate::core::formats::{
    file_content::{Content, StructuredData, StructuredFormatExtras},
    file_format::FileFormat,
    serial::{Deserializer, Serializer},
    structured::{
        base_format::StructuredFileFormat,
        reporting::{StructuredFileReport, StructuredReportOutput},
    },
};

#[derive(Clone, Copy)]
pub struct JsonStructuredFileFormat;

impl Serializer for JsonStructuredFileFormat {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        match data {
            Content::Structured(json, _attrs) => serde_json::to_vec(json)
                .map_err(|e| anyhow::anyhow!("Could not serialize JSON! ({})", e)),
            _ => anyhow::bail!("Unhandled data fallback in JSON serialization!"),
        }
    }
}

impl Deserializer for JsonStructuredFileFormat {
    fn deserialize(&self, input: &[u8]) -> Result<Content> {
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
}

impl StructuredFileReport for JsonStructuredFileFormat {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput> {
        let content = self
            .deserialize(input)
            .expect("Failed to parse JSON for report!");
        let extras_opt = if let Content::Structured(_, attrs) = &content {
            attrs.clone()
        } else {
            None
        };

        Ok(StructuredReportOutput {
            format: self.id().to_owned(),
            input_bytes: input.len(),
            extras: extras_opt,
        })
    }
}

impl FileFormat for JsonStructuredFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["json"];
        formats
    }

    fn id(&self) -> &str {
        self.valid_formats()
            .first()
            .expect("No main format found for File format!")
    }
}

impl StructuredFileFormat for JsonStructuredFileFormat {}
