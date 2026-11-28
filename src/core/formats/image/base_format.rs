use crate::core::formats::{
    file_format::FileFormat,
    image::reporting::ImageFileReport,
    serial::{ImageDeserializer, ImageSerializer},
};

pub trait ImageFileFormat
where
    Self: Send + Sync,
    Self: ImageSerializer + ImageDeserializer,
    Self: ImageFileReport,
    Self: FileFormat,
{
}

static SUPPORTED_EXIF_FORMAT: Vec<&str> = vec!["jpeg", "png"];

pub fn supports_exif<T: ImageFileFormat>(format: T) -> bool {
    return SUPPORTED_EXIF_FORMAT.contains(&format.id());
}
