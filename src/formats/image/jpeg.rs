use anyhow::Result;
use exif::{In, Reader, Tag};
use jpeg_decoder::{Decoder as JpegDecoder, PixelFormat as JpegPixelFormat};
use jpeg_encoder::{ColorType, Encoder as JpegEncoder};
use std::collections::HashMap;
use std::io::Cursor;

use crate::formats::base_format::FileFormat;
use crate::formats::file_content::Content;
use crate::formats::image::{EXIFData, Metadata}; // If using EXIF crate

pub struct JpegFileFormat;
impl FileFormat for JpegFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["jpg", "jpeg", "tiff"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let mut decoder = JpegDecoder::new(Cursor::new(input));
        let pixels = decoder
            .decode()
            .map_err(|e| anyhow::anyhow!("JPEG decode error: {}", e))?;
        let info = decoder.info().ok_or(anyhow::anyhow!("Missing JPEG info"))?;

        // Standardize to RGBA8: Add alpha channel if RGB24, or handle grayscale
        let mut rgba_pixels =
            Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
        match info.pixel_format {
            JpegPixelFormat::RGB24 => {
                for chunk in pixels.chunks(3) {
                    rgba_pixels.extend_from_slice(chunk);
                    rgba_pixels.push(255); // Opaque alpha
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
        metadata.insert("color_space".to_string(), "sRGB".to_string()); // Assume default

        // EXIF extraction (optional: wrap in if-let if crate added)
        let mut exifdata: EXIFData = HashMap::new();
        let exifreader = Reader::new();
        if let Ok(reader) = exifreader.read_raw(Vec::from(input)) {
            if let Some(field) = reader.get_field(Tag::Orientation, In::PRIMARY) {
                exifdata.insert("Orientation".to_string(), field.display_value().to_string());
            }
            // Add more tags as needed (e.g., Make, Model)
        }

        Ok(Content::Image {
            bytes: rgba_pixels,
            format: "RGBA8".to_string(),
            metadata,
            exifdata,
        })
    }

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        // Assuming Vec<u8>, not String
        if let Content::Image {
            bytes,
            format,
            metadata,
            exifdata,
        } = data
        {
            if format != "RGBA8" {
                anyhow::bail!("JPEG serialize requires RGBA8 format");
            }
            let width = metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid width"))?;
            let height = metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<usize>()
                .map_err(|_| anyhow::anyhow!("Invalid height"))?;

            // Convert RGBA8 to RGB8 for JPEG (drop alpha, assume opaque)
            let mut rgb_bytes = Vec::with_capacity(width * height * 3);
            for chunk in bytes.chunks(4) {
                rgb_bytes.extend_from_slice(&chunk[0..3]);
            }

            let mut output = Vec::new();
            let encoder = JpegEncoder::new(&mut output, 90); // Quality 90%
            encoder
                .encode(&rgb_bytes, width as u16, height as u16, ColorType::Rgb)
                .map_err(|e| anyhow::anyhow!("JPEG encode error: {:?}", e))?;

            // EXIF embedding: More complex, skip for now or use exif crate to append

            Ok(output)
        } else {
            anyhow::bail!("Invalid content for JPEG")
        }
    }
}
