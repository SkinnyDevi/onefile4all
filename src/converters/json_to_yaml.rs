use anyhow::Result;

use crate::converters::base_converter::FileConverter;
use crate::formats::base_format::FileFormat;
use crate::formats::file_content::Content;
use crate::formats::json::json_format::JsonFileFormat;
use crate::formats::yaml::yaml_format::YamlFileFormat;

#[derive(Clone, Copy)]
pub struct JsonToYamlFileConverter;
impl FileConverter for JsonToYamlFileConverter {
    fn source_id(&self) -> &'static str {
        JsonFileFormat.id()
    }

    fn target_id(&self) -> &'static str {
        YamlFileFormat.id()
    }

    fn is_bidirectional(&self) -> bool {
        true
    }

    fn convert(&self, input: &Content) -> Result<Content> {
        todo!()
    }

    fn reverse_convert(&self, input: &Content) -> Result<Content> {
        todo!()
    }
}
