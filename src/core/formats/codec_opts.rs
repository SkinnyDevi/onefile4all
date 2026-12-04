#[derive(Clone, Debug, Default, Copy)]
pub struct StructuredCodecOptions {}

#[derive(Clone, Debug, Default, Copy)]
pub struct ImageCodecOptions {
    // Image
    pub quality: u8,
    pub preserve_metadata: bool,
    pub exif: bool,
    pub exif_to_ztxt: bool,
}

impl ImageCodecOptions {
    pub const fn default() -> ImageCodecOptions {
        ImageCodecOptions {
            quality: 85,
            preserve_metadata: true,
            exif: false,
            exif_to_ztxt: false,
        }
    }
}

#[derive(Clone, Debug, Default, Copy)]
pub struct CodecOptions {
    pub structured: StructuredCodecOptions,
    pub image: ImageCodecOptions,
}
