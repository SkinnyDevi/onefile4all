use crate::core::formats::{
    file_format::FileFormat,
    image::reporting::{ImageFileReport, ImageFileReportPrinter},
    serial::{ImageDeserializer, ImageSerializer},
};

pub trait ImageFileFormat
where
    Self: Send + Sync,
    Self: ImageSerializer + ImageDeserializer,
    Self: ImageFileReport + ImageFileReportPrinter,
    Self: FileFormat,
{
}

static SUPPORTED_EXIF_FORMAT: &[&str] = &["json", "png"];

pub fn supports_exif(format: &impl ImageFileFormat) -> bool {
    return SUPPORTED_EXIF_FORMAT.contains(&format.id());
}
