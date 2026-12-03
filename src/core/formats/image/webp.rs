use std::io::Cursor;

use image::ImageReader;

use crate::core::formats::{
    file_content::{Content, ImageFormatExtras},
    file_format::FileFormat,
    image::{
        EXIFData, Metadata,
        base_format::ImageFileFormat,
        reporting::{ImageFileReport, ImageFileReportPrinter},
    },
    serial::{ImageDeserializer, ImageSerializer},
};

static DEFAULT_QUALITY: u8 = 85;

pub struct WebpImageFileFormat;

impl ImageSerializer for WebpImageFileFormat {
    fn serialize(
        &self,
        _data: &Content,
        quality: Option<u8>,
        preserve_metadata: Option<bool>,
    ) -> anyhow::Result<Vec<u8>> {
        let _quality = quality.unwrap_or(DEFAULT_QUALITY);
        let _preserve_metadata = preserve_metadata.unwrap_or(true);
        todo!()
    }
}

impl ImageDeserializer for WebpImageFileFormat {
    fn deserialize(&self, raw: &[u8], quality: Option<u8>) -> anyhow::Result<Content> {
        let _quality = quality.unwrap_or(DEFAULT_QUALITY);

        let img = ImageReader::new(Cursor::new(raw))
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
}

impl ImageFileReport for WebpImageFileFormat {
    fn report(&self, _input: &[u8]) -> anyhow::Result<super::reporting::ImageReportOutput> {
        todo!()
    }
}

impl ImageFileReportPrinter for WebpImageFileFormat {
    fn print_report(&self, report: &super::reporting::ImageReportOutput) -> anyhow::Result<()> {
        todo!()
    }
}

impl FileFormat for WebpImageFileFormat {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["webp"]
    }
}

impl ImageFileFormat for WebpImageFileFormat {}
