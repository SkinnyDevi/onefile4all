#[derive(Clone, Debug, Default, Copy)]
pub struct PngImageCodecOptions {
    pub exif_to_ztxt: bool,
}

impl PngImageCodecOptions {
    pub const fn default() -> PngImageCodecOptions {
        PngImageCodecOptions {
            exif_to_ztxt: false,
        }
    }
}
