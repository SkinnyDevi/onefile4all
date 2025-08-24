use anyhow::Result;
use png::{
    ColorType as PngColorType, Compression, Decoder as PngDecoder, Encoder as PngEncoder,
    FilterType,
};
use std::{
    collections::HashMap,
    io::{BufWriter, Cursor},
};

use crate::formats::{
    base_format::FileFormat,
    file_content::Content,
    image::{EXIFData, Metadata},
};

pub struct PngFileFormat;
impl FileFormat for PngFileFormat {
    fn valid_formats(&self) -> Vec<&str> {
        let formats: Vec<&str> = vec!["png"];
        formats
    }

    fn parse(&self, input: &[u8]) -> Result<Content> {
        let decoder = PngDecoder::new(Cursor::new(input));
        let mut reader = decoder
            .read_info()
            .map_err(|e| anyhow::anyhow!("PNG decode error: {}", e))?;
        let mut pixels = vec![0; reader.output_buffer_size()];
        reader
            .next_frame(&mut pixels)
            .map_err(|e| anyhow::anyhow!("PNG frame error: {}", e))?;
        let info = reader.info();

        // Standardize to RGBA8 if not already (PNG supports RGB, RGBA, Gray, etc.)
        let mut rgba_pixels = pixels.clone(); // Clone and convert if needed
        match info.color_type {
            PngColorType::Rgb => {
                rgba_pixels =
                    Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
                for chunk in pixels.chunks(3) {
                    rgba_pixels.extend_from_slice(chunk);
                    rgba_pixels.push(255);
                }
            }
            PngColorType::Grayscale => {
                rgba_pixels =
                    Vec::with_capacity((info.width as usize) * (info.height as usize) * 4);
                for &gray in &pixels {
                    rgba_pixels.push(gray);
                    rgba_pixels.push(gray);
                    rgba_pixels.push(gray);
                    rgba_pixels.push(255);
                }
            }
            PngColorType::Rgba => {} // Already good
            _ => anyhow::bail!("Unsupported PNG color type"),
        }

        let mut metadata: Metadata = HashMap::new();
        metadata.insert("width".to_string(), info.width.to_string());
        metadata.insert("height".to_string(), info.height.to_string());
        // PNG metadata (text chunks) can be extracted via reader.info().text_keys, etc.

        let exifdata: EXIFData = HashMap::new(); // PNG doesn't natively use EXIF, but can map from text chunks if needed

        Ok(Content::Image {
            bytes: rgba_pixels,
            format: "RGBA8".to_string(),
            metadata,
            exifdata,
        })
    }

    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        // Assuming Vec<u8>
        if let Content::Image {
            bytes,
            format,
            metadata,
            ..
        } = data
        {
            if format != "RGBA8" {
                anyhow::bail!("PNG serialize requires RGBA8 format");
            }
            let width = metadata
                .get("width")
                .ok_or(anyhow::anyhow!("Missing width"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid width"))?;
            let height = metadata
                .get("height")
                .ok_or(anyhow::anyhow!("Missing height"))?
                .parse::<u32>()
                .map_err(|_| anyhow::anyhow!("Invalid height"))?;

            let mut output = Vec::new();
            let mut encoder = PngEncoder::new(BufWriter::new(&mut output), width, height);
            encoder.set_color(PngColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(Compression::Default);
            encoder.set_filter(FilterType::NoFilter);
            let mut writer = encoder
                .write_header()
                .map_err(|e| anyhow::anyhow!("PNG header error: {}", e))?;
            writer
                .write_image_data(bytes)
                .map_err(|e| anyhow::anyhow!("PNG write error: {}", e))?;

            // Add metadata/text chunks if needed from metadata/exifdata

            drop(writer); // Ensure writer (and thus BufWriter) is dropped before moving output

            Ok(output)
        } else {
            anyhow::bail!("Invalid content for PNG")
        }
    }
}
