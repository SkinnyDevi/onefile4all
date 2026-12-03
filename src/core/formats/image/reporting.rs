use anyhow::Result;

use crate::core::formats::{
    file_content::{Content, ImageFormatExtras},
    image::{EXIFData, Metadata},
};

pub struct ImageReportOutput {
    pub content: Content,
    pub format: String,
    pub input_bytes: usize,
    pub width: usize,
    pub height: usize,
    pub supports_exif: bool,
    pub metadata: Option<Metadata>,
    pub exifdata: Option<EXIFData>,
    pub extras: Option<ImageFormatExtras>,
}

pub trait ImageFileReport {
    fn report(&self, input: &[u8]) -> Result<ImageReportOutput>;
}

pub trait ImageFileReportPrinter {
    fn print_report(&self, report: &ImageReportOutput) -> Result<()>;
}
