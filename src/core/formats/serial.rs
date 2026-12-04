use anyhow::Result;

use crate::core::formats::{codec_opts::image::ImageCodecOptions, file_content::Content};

pub trait Serializer {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>>;
}

pub trait Deserializer {
    fn deserialize(&self, raw: &[u8]) -> Result<Content>;
}

pub trait ImageSerializer {
    fn serialize(&self, data: &Content, opts: &ImageCodecOptions) -> Result<Vec<u8>>;
}

pub trait ImageDeserializer {
    fn deserialize(&self, raw: &[u8], opts: &ImageCodecOptions) -> Result<Content>;
}
