use crate::core::formats::codec_opts::image::png::PngImageCodecOptions;

pub mod png;

#[derive(Clone, Debug, Default, Copy)]
pub struct ImageCodecOptions {
    // Image
    pub quality: u8,
    pub preserve_metadata: bool,
    pub exif: bool,
    pub png: PngImageCodecOptions,
}

impl ImageCodecOptions {
    pub const fn default() -> ImageCodecOptions {
        ImageCodecOptions {
            quality: 85,
            preserve_metadata: true,
            exif: false,
            png: PngImageCodecOptions::default(),
        }
    }
}
