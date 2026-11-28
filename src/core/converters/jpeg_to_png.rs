use std::collections::HashMap;

use anyhow::{Result, anyhow};

use crate::core::{
    converters::base_converter::{FileConverter, ReverseConverter},
    formats::{
        file_content::{Content, ImageFormatExtras},
        file_format::FileFormat,
        image::{jpeg::JpegImageFileFormat, png::PngImageFileFormat},
    },
};

pub struct JpegToPngImageFileConverter;

fn convert_text_chunks_to_exif(content: &Content) -> Content {
    match content {
        Content::Image { format_extras, .. } => {
            let mut new_content = content.clone();

            if let Some(extras) = format_extras {
                if let Content::Image { exifdata, .. } = &mut new_content {
                    if exifdata.is_none() {
                        *exifdata = Some(HashMap::new());
                    }

                    if let Some(exif) = exifdata {
                        for (key, value) in &extras.png_text_chunk {
                            exif.insert(key.clone(), value.clone());
                        }
                    }
                }
            }

            if let Content::Image { format_extras, .. } = &mut new_content {
                if let Some(extras) = format_extras {
                    extras.png_text_chunk = HashMap::new();
                }
            }

            return new_content;
        }
        _ => content.clone(),
    }
}

fn convert_exif_to_text_chunks(content: &Content) -> Content {
    if let Content::Image { exifdata, .. } = content {
        let mut new_content = content.clone();

        if let Some(exif) = exifdata {
            if let Content::Image { format_extras, .. } = &mut new_content {
                if format_extras.is_none() {
                    *format_extras = Some(ImageFormatExtras::new());
                }

                if let Some(extras) = format_extras {
                    for (key, value) in exif {
                        extras.png_text_chunk.insert(key.clone(), value.clone());
                    }
                }
            }
        }

        if let Content::Image { exifdata, .. } = &mut new_content {
            *exifdata = None;
        }

        return new_content;
    }

    content.clone()
}

impl FileConverter for JpegToPngImageFileConverter {
    fn source_id(&self) -> &'static str {
        JpegImageFileFormat.id()
    }

    fn target_id(&self) -> &'static str {
        PngImageFileFormat.id()
    }

    fn convert(&self, input: &Content) -> Result<Content> {
        match input {
            Content::Image { .. } => {
                return Ok(convert_exif_to_text_chunks(&input));
            }
            _ => Err(anyhow!(
                "Invalid input: Expected Content::Image for JPEG to PNG conversion"
            )),
        }
    }
}

impl ReverseConverter for JpegToPngImageFileConverter {
    fn reverse_convert(&self, input: &Content) -> Result<Content> {
        match input {
            Content::Image { .. } => {
                return Ok(convert_text_chunks_to_exif(&input));
            }
            _ => Err(anyhow!(
                "Invalid input: Expected Content::Image for PNG to JPEG conversion"
            )),
        }
    }
}
