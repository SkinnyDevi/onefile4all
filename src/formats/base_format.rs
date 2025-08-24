use anyhow::Result;

use crate::formats::file_content::Content;

pub trait FileFormat: Send + Sync {
    fn id(&self) -> &'static str;
    fn parse(&self, input: &[u8]) -> Result<Content>;
    fn serialize(&self, data: &Content) -> Result<Vec<u8>>;
}
