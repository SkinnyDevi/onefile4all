use crate::formats::base_format::FileFormat;
use crate::formats::file_content::Content;
use anyhow::Result;

pub const ID: &str = "json";

#[derive(Clone, Copy)]
pub struct JsonFileFormat;
impl FileFormat for JsonFileFormat {
    fn id(&self) -> &'static str {
        ID
    }

    fn parse(&self, input: &Vec<u8>) -> Result<Content> {
        todo!()
    }

    fn serialize(&self, data: &Content) -> Result<String> {
        todo!()
    }
}
