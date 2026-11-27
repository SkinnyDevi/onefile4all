use std::io::Cursor;

use image::ImageReader;

use crate::cli::commands::report::clap_report_options::ReportOptions;
use crate::formats::base_format::FileFormat;
use crate::formats::file_content::{Content, ImageFormatExtras};
use crate::formats::image::{EXIFData, Metadata};

pub struct WebpFileFormat;
impl FileFormat for WebpFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["webp"];
        formats
    }

    fn parse(&self, input: &[u8]) -> anyhow::Result<Content> {
        let img = ImageReader::new(Cursor::new(input))
            .with_guessed_format()
            .expect("Could not start WebP image reader");

        let decoded_img = img.decode().expect("Could not decode WebP image");

        Ok(Content::Image {
            bytes: decoded_img.into_bytes(),
            format: String::from(self.id()),
            metadata: Some(Metadata::new()),
            exifdata: Some(EXIFData::new()),
            format_extras: Some(ImageFormatExtras::new()),
        })
    }

    fn serialize(&self, data: &Content) -> anyhow::Result<Vec<u8>> {
        todo!()
    }

    fn report(&self, input: &[u8], options: ReportOptions) -> anyhow::Result<()> {
        todo!()
    }
}
