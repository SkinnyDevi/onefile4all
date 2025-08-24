use crate::{
    converters::base_converter::FileConverter,
    formats::{
        base_format::FileFormat,
        file_content::Content,
        image::{jpeg::JpegFileFormat, png::PngFileFormat},
    },
};
use anyhow::{Result, anyhow};

pub struct JpegToPngFileConverter;
impl FileConverter for JpegToPngFileConverter {
    fn source_id(&self) -> &'static str {
        JpegFileFormat.id()
    }

    fn target_id(&self) -> &'static str {
        PngFileFormat.id()
    }

    fn is_bidirectional(&self) -> bool {
        true
    }

    fn convert(&self, input: &Content) -> Result<Content> {
        // Ensure input is Content::Image
        match input {
            Content::Image {
                bytes,
                format,
                metadata,
                exifdata,
            } => {
                if format != "RGBA8" {
                    return Err(anyhow!("Input must be in RGBA8 format, got {}", format));
                }
                // Serialize to PNG bytes
                let png_bytes = PngFileFormat.serialize(input)?;
                // Parse back to Content::Image to ensure consistent output
                PngFileFormat.parse(&png_bytes)
            }
            _ => Err(anyhow!(
                "Invalid input: Expected Content::Image for JPEG to PNG conversion"
            )),
        }
    }

    fn reverse_convert(&self, input: &Content) -> Result<Content> {
        // Ensure input is Content::Image
        match input {
            Content::Image {
                bytes,
                format,
                metadata,
                exifdata,
            } => {
                if format != "RGBA8" {
                    return Err(anyhow!("Input must be in RGBA8 format, got {}", format));
                }
                // Serialize to JPEG bytes
                let jpeg_bytes = JpegFileFormat.serialize(input)?;
                // Parse back to Content::Image to ensure consistent output
                JpegFileFormat.parse(&jpeg_bytes)
            }
            _ => Err(anyhow!(
                "Invalid input: Expected Content::Image for PNG to JPEG conversion"
            )),
        }
    }
}
