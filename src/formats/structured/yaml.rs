use crate::cli::commands::report::ReportOptions;
use crate::formats::base_format::FileFormat;
use crate::formats::file_content::{Content, StructuredData};
use anyhow::Result;

#[derive(Clone, Copy)]
pub struct YamlFileFormat;
impl FileFormat for YamlFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["yaml"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let converted_str = str::from_utf8(input).expect("Could not convert bytes to str!");
        let parsed_yaml: Result<StructuredData, serde_yaml::Error> =
            serde_yaml::from_str(converted_str);

        match parsed_yaml {
            Ok(yaml) => Ok(Content::Structured(yaml, None)),
            Err(e) => anyhow::bail!("Malformed YAML! ({})", e),
        }
    }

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

    fn report(&self, input: &[u8], _options: ReportOptions) -> Result<()> {
        let content = self.parse(input).expect("Failed to parse YAML for report!");
        let extras_opt = if let Content::Structured(_, attrs) = &content {
            attrs.clone()
        } else {
            None
        };

        let file_content = if let Content::Structured(yaml, ..) = &content {
            serde_yaml::to_value(yaml)
                .expect("Failed to extract YAML content for report!")
                .as_mapping()
                .cloned()
                .unwrap_or_default()
        } else {
            anyhow::bail!("Failed to extract YAML content for report!");
        };

        println!("YAML Report:");
        println!("- Input Size: {} bytes", input.len());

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

        println!(
            "- Keys: {:?}",
            file_content.into_keys().collect::<Vec<_>>().len()
        );

        Ok(())
    }
}
