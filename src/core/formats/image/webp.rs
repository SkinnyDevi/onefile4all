use std::io::Cursor;

use image::ImageReader;

use crate::core::formats::{
    codec_opts::image::ImageCodecOptions,
    file_content::{Content, ImageFormatExtras},
    file_format::FileFormat,
    image::{
        EXIFData, Metadata,
        base_format::ImageFileFormat,
        reporting::{ImageFileReport, ImageFileReportPrinter, ImageReportOutput},
    },
    serial::{ImageDeserializer, ImageSerializer},
};

pub struct WebpImageFileFormat;

impl ImageSerializer for WebpImageFileFormat {
    fn serialize(&self, _data: &Content, opts: &ImageCodecOptions) -> anyhow::Result<Vec<u8>> {
        let _quality = opts.quality;
        let _preserve_metadata = opts.preserve_metadata;
        todo!()
    }
}

impl ImageDeserializer for WebpImageFileFormat {
    fn deserialize(&self, raw: &[u8], _opts: &ImageCodecOptions) -> anyhow::Result<Content> {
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
    fn report(&self, _input: &[u8]) -> anyhow::Result<ImageReportOutput> {
        todo!()
    }
}

impl ImageFileReportPrinter for WebpImageFileFormat {
    fn print_report(&self, _report: &ImageReportOutput) -> anyhow::Result<()> {
        todo!()
    }
}

impl FileFormat for WebpImageFileFormat {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["webp"]
    }
}

impl ImageFileFormat for WebpImageFileFormat {}
