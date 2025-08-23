use crate::formats::base_format::FileFormat;
use crate::formats::file_content::{Content, StructuredData};
use anyhow::Result;

pub const ID: &str = "yaml";

#[derive(Clone, Copy)]
pub struct YamlFileFormat;
impl FileFormat for YamlFileFormat {
    fn id(&self) -> &'static str {
        ID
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

    fn serialize(&self, data: &Content) -> Result<String> {
        match data {
            Content::Structured(yaml, _attrs) => {
                Ok(serde_yaml::to_string(yaml).expect("Could not serialize YAML!"))
            }
            _ => anyhow::bail!("Unhandled data fallthrough in YAML serialization!"),
        }
    }
}
