use anyhow::Result;

use crate::core::formats::file_content::Content;

pub trait Serializer {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>>;
}

pub trait Deserializer {
    fn deserialize(&self, raw: &[u8]) -> Result<Content>;
}

pub trait ImageSerializer {
    fn serialize(
        &self,
        data: &Content,
        quality: Option<u8>,
        preserve_metadata: Option<bool>,
    ) -> Result<Vec<u8>>;
}

pub trait ImageDeserializer {
    fn deserialize(&self, raw: &[u8], quality: Option<u8>) -> Result<Content>;
}
