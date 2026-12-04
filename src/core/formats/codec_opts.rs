use crate::core::formats::codec_opts::{
    image::ImageCodecOptions, structured::StructuredCodecOptions,
};

pub mod image;
pub mod structured;

#[derive(Clone, Debug, Default, Copy)]
pub struct CodecOptions {
    pub structured: StructuredCodecOptions,
    pub image: ImageCodecOptions,
}
