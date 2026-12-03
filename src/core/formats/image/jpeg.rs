use anyhow::Result;
use img_parts::jpeg::Jpeg;
use img_parts::{Bytes, ImageEXIF};
use jpeg_decoder::{Decoder as JpegDecoder, PixelFormat as JpegPixelFormat};
use jpeg_encoder::{ColorType, Encoder as JpegEncoder};
use std::collections::HashMap;
use std::io::{BufWriter, Cursor};

use crate::core::formats::byte_formatter;
use crate::core::formats::file_content::Content;
use crate::core::formats::file_format::FileFormat;
use crate::core::formats::image::base_format::{self, ImageFileFormat};
use crate::core::formats::image::reporting::{
    ImageFileReport, ImageFileReportPrinter, ImageReportOutput,
};
use crate::core::formats::image::{EXIFData, Metadata};
use crate::core::formats::image::{decoders, encoders};
use crate::core::formats::serial::{ImageDeserializer, ImageSerializer};
use crate::{format_error, log_info};

static DEFAULT_QUALITY: u8 = 85;

pub struct JpegImageFileFormat;

fn jpeg_quality_notify(jpeg_quality: u8) -> Option<Result<Content>> {
    if jpeg_quality > 100 {
        return Some(Err(anyhow::anyhow!(
            "JPEG quality must be between 0 and 100, got {}!",
            jpeg_quality
        )));
    } else if jpeg_quality < 1 {
        return Some(Err(anyhow::anyhow!(
            "JPEG quality must be between 0 and 100, got {}!",
            jpeg_quality
        )));
    } else if jpeg_quality != 85 {
        log_info!("Using JPEG with quality {}", jpeg_quality);
    }
    None
}

fn deserialize_exifdata(input: &[u8]) -> Option<EXIFData> {
    let jpeg = Jpeg::from_bytes(input.to_vec().into()).expect("Failed to parse JPEG for EXIF");
    let exif_metadata = jpeg.exif();
    if let Some(exif) = exif_metadata {
        let exif_data = decoders::exif::parse_exif(exif.to_vec().as_slice())
            .expect(format_error!("Failed to parse EXIF data"));
        return Some(exif_data);
    }

    None
}

fn serialize_exifdata(exif: &Option<EXIFData>) -> Option<Vec<u8>> {
    if let Some(exif) = exif {
        if !exif.is_empty() {
            return Some(encoders::exif::exifdata_to_user_comment_bytes(exif));
        }
    }

    None
}

impl ImageSerializer for JpegImageFileFormat {
    fn serialize(
        &self,
        data: &Content,
        quality: Option<u8>,
        preserve_metadata: Option<bool>,
    ) -> Result<Vec<u8>> {
        if let Content::Image {
            bytes,
            metadata,
            exifdata,
            ..
        } = data
        {
            let quality = quality.unwrap_or(DEFAULT_QUALITY);
            let preserve_metadata = preserve_metadata.unwrap_or(true);

            let img_metadata = metadata
                .as_ref()
                .expect("JPEG serialize did not find metadata!");
            let width = img_metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid width"))?;
            let height = img_metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid height"))?;

            let mut rgb_bytes = Vec::with_capacity(width * height * 3);
            for chunk in bytes.chunks(4) {
                rgb_bytes.extend_from_slice(&chunk[0..3]);
            }

            let mut image_bytes = Vec::new();
            let encoder = JpegEncoder::new(&mut image_bytes, quality);
            encoder
                .encode(&rgb_bytes, width as u16, height as u16, ColorType::Rgb)
                .map_err(|e| anyhow::anyhow!("JPEG encode error: {:?}", e))?;

            if !preserve_metadata {
                return Ok(image_bytes);
            }

            return match serialize_exifdata(exifdata) {
                Some(exif_bytes) => {
                    let mut img = Jpeg::from_bytes(Bytes::from(image_bytes)).map_err(|e| {
                        anyhow::anyhow!("Failed to parse JPEG for EXIF insertion: {}", e)
                    })?;

                    let mut image_bytes_with_exif = Vec::new();
                    {
                        let mut buff = BufWriter::new(&mut image_bytes_with_exif);
                        img.set_exif(Some(Bytes::from(exif_bytes)));
                        img.encoder().write_to(&mut buff).map_err(|e| {
                            anyhow::anyhow!("Failed to serialize JPEG with EXIF: {}", e)
                        })?;
                    }

                    return Ok(image_bytes_with_exif);
                }
                None => Ok(image_bytes),
            };
        } else {
            anyhow::bail!("Invalid content for JPEG")
        }
    }
}

impl ImageDeserializer for JpegImageFileFormat {
    fn deserialize(&self, raw: &[u8], quality: Option<u8>) -> Result<Content> {
        let quality = quality.unwrap_or(DEFAULT_QUALITY);

        let mut decoder = JpegDecoder::new(Cursor::new(raw));
        let pixels = decoder
            .decode()
            .map_err(|e| anyhow::anyhow!("JPEG decode error! ({})", e))?;
        let info = decoder
            .info()
            .ok_or(anyhow::anyhow!("Missing JPEG info!"))?;

        let mut rgba_pixels =
            Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
        match info.pixel_format {
            JpegPixelFormat::RGB24 => {
                for chunk in pixels.chunks(3) {
                    rgba_pixels.extend_from_slice(chunk);
                    rgba_pixels.push(255);
                }
            }
            JpegPixelFormat::L8 => {
                for &gray in &pixels {
                    rgba_pixels.push(gray); // R
                    rgba_pixels.push(gray); // G
                    rgba_pixels.push(gray); // B
                    rgba_pixels.push(255); // A
                }
            }
            _ => anyhow::bail!("Unsupported JPEG pixel format"),
        }

        let mut metadata: Metadata = HashMap::new();
        metadata.insert("width".to_string(), info.width.to_string());
        metadata.insert("height".to_string(), info.height.to_string());

        let exifdata = deserialize_exifdata(raw);
        if let Some(err) = jpeg_quality_notify(quality) {
            return err;
        }

        Ok(Content::Image {
            bytes: rgba_pixels,
            format: String::from(self.id()),
            metadata: Some(metadata),
            exifdata,
            format_extras: None,
        })
    }
}

impl ImageFileReport for JpegImageFileFormat {
    fn report(&self, input: &[u8]) -> Result<ImageReportOutput> {
        let content = self
            .deserialize(input, Some(DEFAULT_QUALITY))
            .expect("Failed to parse JPEG for report!");
        let (metadata, exifdata, extra_opts) = match content.clone() {
            Content::Image {
                metadata,
                exifdata,
                format_extras,
                ..
            } => (metadata, exifdata, format_extras),
            _ => (None, None, None),
        };

        let size_data = metadata.clone().unwrap_or_default();
        let width = size_data
            .get("width")
            .ok_or(anyhow::anyhow!("Missing height"))?
            .parse::<usize>()
            .expect("Invalid width");
        let height = size_data
            .get("height")
            .ok_or(anyhow::anyhow!("Missing height"))?
            .parse::<usize>()
            .expect("Invalid height");

        Ok(ImageReportOutput {
            content,
            format: self.id().to_owned(),
            input_bytes: input.len(),
            width,
            height,
            supports_exif: base_format::supports_exif(self),
            metadata,
            exifdata,
            extras: extra_opts,
        })
    }
}

impl ImageFileReportPrinter for JpegImageFileFormat {
    fn print_report(&self, report: &ImageReportOutput) -> Result<()> {
        println!("JPEG Report:");
        println!(
            "- Input Size: {} bytes ({})",
            report.input_bytes,
            byte_formatter::format_bytes(report.input_bytes)
        );
        println!("- Width: {} pixels", report.width);
        println!("- Height: {} pixels", report.height);
        println!("- Metadata: {:?}", report.metadata);
        println!("- EXIF Data: {:?}", report.exifdata);

        Ok(())
    }
}

impl FileFormat for JpegImageFileFormat {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["jpg", "jpeg"]
    }
}

impl ImageFileFormat for JpegImageFileFormat {}
